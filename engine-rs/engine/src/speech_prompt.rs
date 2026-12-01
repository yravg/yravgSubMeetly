//! Pure Whisper initial-prompt builder and prompt-echo guard.

use std::collections::HashSet;

/// Output prompt is strictly under 600 characters.
pub const MAX_PROMPT_CHARS: usize = 599;
/// Output prompt is strictly under 200 Whisper tokens when a tokenizer is available.
pub const MAX_PROMPT_TOKENS: usize = 199;
/// Default cap on the previous caption line.
pub const MAX_PREV_CHARS: usize = 300;
/// Cap on the previous caption line for dense scripts (th, lo, km, my) where each
/// character takes several Whisper tokens.
pub const MAX_PREV_DENSE_CHARS: usize = 100;

fn has_dense_asean_script(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c,
            '\u{0E00}'..='\u{0E7F}'
                | '\u{0E80}'..='\u{0EFF}'
                | '\u{1780}'..='\u{17FF}'
                | '\u{19E0}'..='\u{19FF}'
                | '\u{1000}'..='\u{109F}'
                | '\u{A9E0}'..='\u{A9FF}'
                | '\u{AA60}'..='\u{AA7F}'
        )
    })
}

fn take_tail_chars(s: &str, max_chars: usize) -> String {
    let total = s.chars().count();
    if total <= max_chars {
        return s.to_string();
    }
    s.chars()
        .skip(total - max_chars)
        .collect::<String>()
        .trim()
        .to_string()
}

/// Trim the previous caption line to at most 300 characters, or 100 for th/lo/km/my.
pub fn trim_prev_line(prev: &str, lang: Option<&str>) -> String {
    let trimmed = prev.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let cap = if matches!(lang, Some("th" | "lo" | "km" | "my")) || has_dense_asean_script(trimmed)
    {
        MAX_PREV_DENSE_CHARS
    } else {
        MAX_PREV_CHARS
    };
    take_tail_chars(trimmed, cap)
}

/// Order pack terms: terms already heard in this session first, then remaining pack terms
/// in file order. Deduplicated case-insensitively.
pub fn order_terms(pack_terms: &[String], heard_in_session: &[String]) -> Vec<String> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    let heard_keys: HashSet<String> = heard_in_session
        .iter()
        .map(|t| t.trim().to_lowercase())
        .filter(|t| !t.is_empty())
        .collect();

    // First: pack terms already heard in this session (in session order if present in pack,
    // or pack order). Preserve pack spelling.
    for heard in heard_in_session {
        let key = heard.trim().to_lowercase();
        if key.is_empty() || seen.contains(&key) {
            continue;
        }
        if let Some(pack_term) = pack_terms.iter().find(|t| t.trim().to_lowercase() == key) {
            let t = pack_term.trim();
            if !t.is_empty() {
                seen.insert(key);
                out.push(t.to_string());
            }
        }
    }

    // Second: remaining pack terms in file order.
    for term in pack_terms {
        let t = term.trim();
        if t.is_empty() {
            continue;
        }
        let key = t.to_lowercase();
        if seen.contains(&key) || heard_keys.contains(&key) {
            continue;
        }
        seen.insert(key);
        out.push(t.to_string());
    }
    out
}

fn format_prompt(terms: &[String], prev: &str) -> String {
    match (terms.is_empty(), prev.is_empty()) {
        (true, true) => String::new(),
        (true, false) => prev.to_string(),
        (false, true) => terms.join(", "),
        (false, false) => format!("{}. {prev}", terms.join(", ")),
    }
}

/// Build the Whisper initial prompt within `char_budget` (clamped < 600) and optional
/// `token_counter` (< 200 Whisper tokens).
/// Format: terms joined by `", "`, then `". "`, then the previous line.
pub fn build_prompt(
    prev: Option<&str>,
    pack_terms: &[String],
    heard_in_session: &[String],
    lang: Option<&str>,
    char_budget: usize,
    token_counter: Option<&dyn Fn(&str) -> usize>,
) -> String {
    let max_chars = char_budget.min(MAX_PROMPT_CHARS);
    if max_chars == 0 {
        return String::new();
    }
    let fits = |candidate: &str| -> bool {
        if candidate.chars().count() > max_chars {
            return false;
        }
        if let Some(count_fn) = token_counter {
            if count_fn(candidate) > MAX_PROMPT_TOKENS {
                return false;
            }
        }
        true
    };

    let mut prev_clean = prev.map(|p| trim_prev_line(p, lang)).unwrap_or_default();
    // Ensure prev alone fits within both character and token budgets.
    while !prev_clean.is_empty() && !fits(&prev_clean) {
        let len = prev_clean.chars().count();
        if len <= 1 {
            prev_clean.clear();
            break;
        }
        prev_clean = take_tail_chars(&prev_clean, len - (len / 5).max(1));
    }

    let ordered = order_terms(pack_terms, heard_in_session);
    let mut chosen: Vec<String> = Vec::new();
    for term in ordered {
        chosen.push(term);
        let candidate = format_prompt(&chosen, &prev_clean);
        if !fits(&candidate) {
            chosen.pop();
            // Stop once adding even a short term wouldn't fit? Continue trying shorter
            // terms would break priority order, so stop cleanly here.
            break;
        }
    }
    format_prompt(&chosen, &prev_clean)
}

fn normalize_ws_lower(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn words_lower(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Echo guard. In near-silence Whisper can write its prompt back as if it were speech; real speech
/// that repeats a few words of the previous line must survive. So only these count as an echo:
/// three or more comma-separated items that are all prompt terms (the term list read back), the
/// previous line repeated word for word (three or more words), or a run of eight or more words
/// copied from the prompt.
pub fn is_prompt_echo(source: &str, prompt: &str, prev: &str) -> bool {
    let src_words = words_lower(source);
    if src_words.is_empty() || prompt.trim().is_empty() {
        return false;
    }
    let terms: HashSet<String> = prompt
        .split([',', '.'])
        .map(normalize_ws_lower)
        .filter(|t| !t.is_empty())
        .collect();
    let parts: Vec<String> = source
        .split([',', '.', ';'])
        .map(normalize_ws_lower)
        .filter(|t| !t.is_empty())
        .collect();
    if parts.len() >= 3 && parts.iter().all(|p| terms.contains(p)) {
        return true;
    }
    if src_words.len() >= 3 && src_words == words_lower(prev) {
        return true;
    }
    src_words.len() >= 8
        && words_lower(prompt)
            .windows(src_words.len())
            .any(|w| w == src_words.as_slice())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_puts_heard_terms_first_then_file_order() {
        let pack: Vec<String> = ["SIMOPS", "PTTEP", "J-tube", "RFSU", "HUC"]
            .into_iter()
            .map(String::from)
            .collect();
        let heard: Vec<String> = ["RFSU", "j-tube"].into_iter().map(String::from).collect();
        let ordered = order_terms(&pack, &heard);
        assert_eq!(ordered, vec!["RFSU", "J-tube", "SIMOPS", "PTTEP", "HUC"]);
    }

    #[test]
    fn budget_caps_chars_under_600_and_tokens_under_200() {
        let pack: Vec<String> = (0..120).map(|i| format!("TermNumber{i:03}")).collect();
        let prev = "We will review the offshore installation schedule after lunch.";
        let p = build_prompt(Some(prev), &pack, &[], Some("en"), 1000, None);
        assert!(p.chars().count() < 600, "len={}", p.chars().count());
        assert!(p.ends_with(&format!(". {prev}")), "{p}");

        // With a stubbed tokenizer (1 token per 2 chars), output stays < 200 tokens.
        let tok = |s: &str| s.chars().count().div_ceil(2);
        let p_tok = build_prompt(Some(prev), &pack, &[], Some("en"), 1000, Some(&tok));
        assert!(tok(&p_tok) < 200, "tokens={}", tok(&p_tok));
        assert!(p_tok.chars().count() < 600);
    }

    #[test]
    fn prev_line_is_capped_at_300_default_and_100_for_thai_lao_khmer_burmese() {
        let long_en = "a".repeat(400);
        assert_eq!(trim_prev_line(&long_en, Some("en")).chars().count(), 300);

        let long_th = "ส".repeat(200);
        assert_eq!(trim_prev_line(&long_th, Some("th")).chars().count(), 100);
        // Script auto-detected even when lang is None or "auto".
        assert_eq!(trim_prev_line(&long_th, None).chars().count(), 100);
        assert_eq!(
            trim_prev_line(&"ລ".repeat(150), Some("lo")).chars().count(),
            100
        );
        assert_eq!(
            trim_prev_line(&"ក".repeat(150), Some("km")).chars().count(),
            100
        );
        assert_eq!(
            trim_prev_line(&"မ".repeat(150), Some("my")).chars().count(),
            100
        );
    }

    #[test]
    fn echo_guard_drops_prompt_read_back_and_keeps_real_repeats() {
        let prev = "We start the hook-up next week.";
        let prompt = format!("SIMOPS, PTTEP, J-tube, RFSU, HUC. {prev}");
        // The term list read back.
        assert!(is_prompt_echo("SIMOPS, PTTEP, J-tube", &prompt, prev));
        assert!(is_prompt_echo("HUC, RFSU, PTTEP.", &prompt, prev));
        // The previous line repeated word for word.
        assert!(is_prompt_echo(
            "We start the hook-up next week",
            &prompt,
            prev
        ));
        // A long run copied from the prompt.
        assert!(is_prompt_echo(
            "HUC. We start the hook-up next week.",
            &prompt,
            prev
        ));
        // Real speech that repeats part of the previous line, or says pack terms, stays.
        assert!(!is_prompt_echo("next week", &prompt, prev));
        assert!(!is_prompt_echo(
            "start the hook-up next week",
            &prompt,
            prev
        ));
        assert!(!is_prompt_echo("SIMOPS", &prompt, prev));
        assert!(!is_prompt_echo("HUC RFSU PTTEP SIMOPS", &prompt, prev));
        assert!(!is_prompt_echo(
            "PTTEP approved the SIMOPS plan for next week.",
            &prompt,
            prev
        ));
        // No prompt, no echo.
        assert!(!is_prompt_echo("SIMOPS, PTTEP, HUC", "", ""));
    }
}
