//! Glossary CSV parser and heard-as / translation replacement engine.
//! Rust port of `src/lib/glossary.js` — golden-tested for byte-for-byte parity.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub const GLOSSARY_MAX: usize = 500;
pub const TERM_MAX: usize = 80;
pub const TRANSLATION_MAX: usize = 120;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlossaryEntry {
    pub term: String,
    pub heard: Vec<String>,
    pub translation: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CsvError {
    pub line: usize,
    pub msg: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseResult {
    pub entries: Vec<GlossaryEntry>,
    pub errors: Vec<CsvError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Source,
    Translation,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    pub from: String,
    pub to: String,
    pub at: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyResult {
    pub text: String,
    pub marks: Vec<Mark>,
}

fn is_lang_code_prefix(part: &str) -> Option<(&str, &str)> {
    let (prefix, rest) = part.split_once(':')?;
    let valid = (2..=3).contains(&prefix.len()) && prefix.bytes().all(|b| b.is_ascii_lowercase());
    valid.then_some((prefix, rest))
}

/// Resolve a translation cell for `lang`.
/// If every `|`-separated part matches `^[a-z]{2,3}:`, return the matching language's value
/// (or `None` if absent); otherwise treat the cell as a plain translation for any target.
pub fn translation_for<'a>(cell: &'a str, lang: &str) -> Option<&'a str> {
    let raw = cell.trim();
    if raw.is_empty() {
        return None;
    }
    let parts: Vec<&str> = raw.split('|').map(str::trim).collect();
    if parts.iter().all(|p| is_lang_code_prefix(p).is_some()) {
        let code = lang
            .trim()
            .to_lowercase()
            .split(['-', '_'])
            .next()
            .unwrap_or("")
            .to_string();
        if code.is_empty() {
            return None;
        }
        for part in parts {
            if let Some((prefix, rest)) = is_lang_code_prefix(part) {
                if prefix == code {
                    let v = rest.trim();
                    return (!v.is_empty()).then_some(v);
                }
            }
        }
        return None;
    }
    Some(raw)
}

/// True for scripts written without inter-word spaces (Han, kana, Thai, Lao, Khmer, Myanmar).
fn has_no_boundary_script(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c,
            '\u{3040}'..='\u{309F}'
                | '\u{30A0}'..='\u{30FF}'
                | '\u{31F0}'..='\u{31FF}'
                | '\u{FF66}'..='\u{FF9F}'
                | '\u{3400}'..='\u{4DBF}'
                | '\u{4E00}'..='\u{9FFF}'
                | '\u{F900}'..='\u{FAFF}'
                | '\u{20000}'..='\u{2FA1F}'
                | '\u{0E00}'..='\u{0E7F}'
                | '\u{0E80}'..='\u{0EFF}'
                | '\u{1780}'..='\u{17FF}'
                | '\u{19E0}'..='\u{19FF}'
                | '\u{1000}'..='\u{109F}'
                | '\u{A9E0}'..='\u{A9FF}'
                | '\u{AA60}'..='\u{AA7F}'
        )
    })
}

/// Matches JS `[\p{L}\p{N}_]`.
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn is_all_caps(s: &str) -> bool {
    s.chars().any(char::is_uppercase) && !s.chars().any(char::is_lowercase)
}

/// Case-insensitive prefix match against a pre-lowercased needle. Returns matched byte length.
fn match_prefix_ci(haystack: &str, needle_lower: &str) -> Option<usize> {
    let mut h_indices = haystack.char_indices();
    let mut n_chars = needle_lower.chars().peekable();
    let mut matched_end = 0usize;
    while n_chars.peek().is_some() {
        let (idx, ch) = h_indices.next()?;
        for lc in ch.to_lowercase() {
            if n_chars.next() != Some(lc) {
                return None;
            }
        }
        matched_end = idx + ch.len_utf8();
    }
    Some(matched_end)
}

struct Variant {
    key: String,
    key_utf16_len: usize,
    to: String,
    no_boundary: bool,
}

/// One-pass, longest-first, case-insensitive replacement with Unicode word boundaries
/// (no boundaries for Han, kana, Thai, Lao, Khmer or Myanmar terms).
pub fn apply_glossary(
    text: &str,
    entries: &[GlossaryEntry],
    mode: Mode,
    lang: &str,
) -> ApplyResult {
    if entries.is_empty() || text.is_empty() {
        return ApplyResult {
            text: text.to_string(),
            marks: Vec::new(),
        };
    }
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut variants: Vec<Variant> = Vec::new();
    for entry in entries {
        let to = match mode {
            Mode::Translation => translation_for(&entry.translation, lang).unwrap_or(&entry.term),
            Mode::Source => &entry.term,
        };
        let all =
            std::iter::once(entry.term.as_str()).chain(entry.heard.iter().map(String::as_str));
        for v in all {
            if v.is_empty() {
                continue;
            }
            let key = v.to_lowercase();
            if seen.contains_key(&key) {
                continue;
            }
            seen.insert(key.clone(), variants.len());
            variants.push(Variant {
                key_utf16_len: key.encode_utf16().count(),
                no_boundary: has_no_boundary_script(&key),
                key,
                to: to.to_string(),
            });
        }
    }
    if variants.is_empty() {
        return ApplyResult {
            text: text.to_string(),
            marks: Vec::new(),
        };
    }
    // Rust's sort is stable, matching JS Array.prototype.sort on equal lengths.
    variants.sort_by(|a, b| b.key_utf16_len.cmp(&a.key_utf16_len));

    let mut out = String::with_capacity(text.len());
    let mut out_utf16 = 0usize;
    let mut marks = Vec::new();
    let mut i = 0usize;
    while i < text.len() {
        let prev_char = text[..i].chars().next_back();
        let rest = &text[i..];
        let mut matched_opt: Option<(usize, &str)> = None;
        for var in &variants {
            let Some(mlen) = match_prefix_ci(rest, &var.key) else {
                continue;
            };
            if !var.no_boundary {
                if prev_char.is_some_and(is_word_char) {
                    continue;
                }
                let next_char = rest[mlen..].chars().next();
                if next_char.is_some_and(is_word_char) {
                    continue;
                }
            }
            matched_opt = Some((mlen, &var.to));
            break;
        }
        if let Some((mlen, to)) = matched_opt {
            let matched = &rest[..mlen];
            if matched == to
                || (matched.to_lowercase() == to.to_lowercase()
                    && is_all_caps(to)
                    && !is_all_caps(matched))
            {
                out.push_str(matched);
                out_utf16 += matched.encode_utf16().count();
            } else {
                marks.push(Mark {
                    from: matched.to_string(),
                    to: to.to_string(),
                    at: out_utf16,
                });
                out.push_str(to);
                out_utf16 += to.encode_utf16().count();
            }
            i += mlen;
        } else {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            out_utf16 += ch.len_utf16();
            i += ch.len_utf8();
        }
    }
    ApplyResult { text: out, marks }
}

/// Return the entries whose term (or a heard form) appears in `text`, in pack order.
pub fn terms_in_text<'a>(text: &str, entries: &'a [GlossaryEntry]) -> Vec<&'a GlossaryEntry> {
    if text.is_empty() || entries.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    for entry in entries {
        let key = entry.term.to_lowercase();
        if key.is_empty() {
            continue;
        }
        let no_boundary = has_no_boundary_script(&key);
        let mut hit = false;
        for (i, _) in text.char_indices() {
            if let Some(mlen) = match_prefix_ci(&text[i..], &key) {
                if no_boundary
                    || (!text[..i].chars().next_back().is_some_and(is_word_char)
                        && !text[i + mlen..].chars().next().is_some_and(is_word_char))
                {
                    hit = true;
                    break;
                }
            }
        }
        if hit {
            found.push(entry);
        }
    }
    found
}

struct RawRow {
    line: usize,
    cells: Vec<String>,
    open: bool,
}

fn csv_rows(text: &str) -> Vec<RawRow> {
    let mut out = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut line = 1usize;
    let mut start = 1usize;
    let mut was_quoted = false;
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0usize;

    let end_row = |out: &mut Vec<RawRow>,
                   row: &mut Vec<String>,
                   cell: &mut String,
                   was_quoted: &mut bool,
                   start: &mut usize,
                   line: usize| {
        row.push(std::mem::take(cell));
        out.push(RawRow {
            line: *start,
            cells: std::mem::take(row),
            open: false,
        });
        *was_quoted = false;
        *start = line + 1;
    };

    while i < chars.len() {
        let ch = chars[i];
        if quoted {
            if ch == '"' && chars.get(i + 1) == Some(&'"') {
                cell.push('"');
                i += 1;
            } else if ch == '"' {
                quoted = false;
            } else {
                if ch == '\n' {
                    line += 1;
                }
                cell.push(ch);
            }
        } else if ch == '"' && cell.is_empty() {
            quoted = true;
            was_quoted = true;
        } else if ch == ',' {
            row.push(std::mem::take(&mut cell));
            was_quoted = false;
        } else if ch == '\n' || ch == '\r' {
            if ch == '\r' && chars.get(i + 1) == Some(&'\n') {
                i += 1;
            }
            if !cell.is_empty() || !row.is_empty() || was_quoted {
                end_row(
                    &mut out,
                    &mut row,
                    &mut cell,
                    &mut was_quoted,
                    &mut start,
                    line,
                );
            }
            line += 1;
            start = line;
        } else {
            cell.push(ch);
        }
        i += 1;
    }
    if quoted {
        out.push(RawRow {
            line: start,
            cells: Vec::new(),
            open: true,
        });
    } else if !cell.is_empty() || !row.is_empty() {
        end_row(
            &mut out,
            &mut row,
            &mut cell,
            &mut was_quoted,
            &mut start,
            line,
        );
    }
    out
}

/// Trim whitespace including a leading UTF-8 BOM (matching JS `String.prototype.trim()`).
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

/// Parse `term,heard_as,translation` CSV with the same rules, limits and errors as `glossary.js`.
pub fn parse_csv(text: &str) -> ParseResult {
    let mut entries: Vec<GlossaryEntry> = Vec::new();
    let mut by_key: HashMap<String, usize> = HashMap::new();
    let mut errors: Vec<CsvError> = Vec::new();
    let mut first = true;

    for r in csv_rows(text) {
        let is_first = first;
        first = false;
        if r.open {
            errors.push(CsvError {
                line: r.line,
                msg: "unclosed quote".to_string(),
            });
            continue;
        }
        let term = r.cells.first().map(|s| js_trim(s)).unwrap_or("");
        let heard = r.cells.get(1).map(|s| js_trim(s)).unwrap_or("");
        let translation = r.cells.get(2).map(|s| js_trim(s)).unwrap_or("");
        if is_first && term.to_lowercase() == "term" {
            continue;
        }
        if term.is_empty() {
            errors.push(CsvError {
                line: r.line,
                msg: "term is empty".to_string(),
            });
            continue;
        }
        if term.chars().count() > TERM_MAX {
            errors.push(CsvError {
                line: r.line,
                msg: format!("term longer than {TERM_MAX} characters"),
            });
            continue;
        }
        if translation.chars().count() > TRANSLATION_MAX {
            errors.push(CsvError {
                line: r.line,
                msg: format!("translation longer than {TRANSLATION_MAX} characters"),
            });
            continue;
        }
        let variants: Vec<String> = heard
            .split('|')
            .map(js_trim)
            .filter(|h| !h.is_empty())
            .map(str::to_string)
            .collect();
        if variants.iter().any(|h| h.chars().count() > TERM_MAX) {
            errors.push(CsvError {
                line: r.line,
                msg: format!("heard-as longer than {TERM_MAX} characters"),
            });
            continue;
        }
        let key = term.to_lowercase();
        if by_key.len() >= GLOSSARY_MAX && !by_key.contains_key(&key) {
            errors.push(CsvError {
                line: r.line,
                msg: format!("limit of {GLOSSARY_MAX} terms reached; the rest were not imported"),
            });
            break;
        }
        let entry = GlossaryEntry {
            term: term.to_string(),
            heard: variants,
            translation: translation.to_string(),
        };
        if let Some(&idx) = by_key.get(&key) {
            entries[idx] = entry;
        } else {
            by_key.insert(key, entries.len());
            entries.push(entry);
        }
    }
    ParseResult { entries, errors }
}

fn csv_cell(s: &str) -> String {
    if s.contains(['"', ',', '\r', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub fn to_csv(entries: &[GlossaryEntry]) -> String {
    let mut lines = Vec::with_capacity(entries.len() + 1);
    lines.push("term,heard_as,translation".to_string());
    for e in entries {
        let heard = e.heard.join("|");
        lines.push(format!(
            "{},{},{}",
            csv_cell(&e.term),
            csv_cell(&heard),
            csv_cell(&e.translation)
        ));
    }
    format!("{}\r\n", lines.join("\r\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_round_trips_and_reports_errors_and_limits() {
        let entries = vec![
            GlossaryEntry {
                term: "Smith, J.".into(),
                heard: vec!["smith j".into(), "smyth".into()],
                translation: "Smith \"J.\"".into(),
            },
            GlossaryEntry {
                term: "OK".into(),
                heard: vec![],
                translation: String::new(),
            },
        ];
        let csv = to_csv(&entries);
        assert_eq!(
            csv,
            "term,heard_as,translation\r\n\"Smith, J.\",smith j|smyth,\"Smith \"\"J.\"\"\"\r\nOK,,\r\n"
        );
        let back = parse_csv(&csv);
        assert_eq!(back.entries, entries);
        assert!(back.errors.is_empty());

        let r = parse_csv("term,heard_as,translation\n,x,y\nGood,g,\n\"unclosed,a,b");
        assert_eq!(r.entries.len(), 1);
        assert_eq!(r.entries[0].term, "Good");
        assert_eq!(r.errors.len(), 2);
        assert_eq!(r.errors[0].line, 2);
        assert!(r.errors[0].msg.contains("term"));
        assert_eq!(r.errors[1].msg, "unclosed quote");

        let many_csv: String = (0..GLOSSARY_MAX + 5).map(|i| format!("T{i},,\n")).collect();
        let many = parse_csv(&many_csv);
        assert_eq!(many.entries.len(), GLOSSARY_MAX);
        assert!(many.errors.last().unwrap().msg.contains("limit"));

        // Duplicate term merges case-insensitively (last wins, preserving slot).
        let dup = parse_csv("A,x,\nB,z,\na,y,\n");
        assert_eq!(dup.entries.len(), 2);
        assert_eq!(dup.entries[0].term, "a");
        assert_eq!(dup.entries[0].heard, vec!["y"]);
        assert_eq!(dup.entries[1].term, "B");

        // Leading BOM is stripped so header is recognized.
        let bom = parse_csv("\u{FEFF}term,heard_as,translation\nA,b,\n");
        assert_eq!(bom.entries.len(), 1);
        assert_eq!(bom.entries[0].term, "A");
        assert!(bom.errors.is_empty());
    }

    #[test]
    fn golden_matches_js_apply_glossary() {
        #[derive(Deserialize)]
        struct GoldenCase {
            name: String,
            text: String,
            entries: Vec<GlossaryEntry>,
            mode: String,
            lang: String,
            expected: ApplyResult,
        }
        let raw = include_str!("../tests/data/glossary-golden.json");
        let cases: Vec<GoldenCase> = serde_json::from_str(raw).expect("valid golden json");
        assert!(
            cases.len() >= 40,
            "expected >= 40 golden cases, got {}",
            cases.len()
        );
        for c in cases {
            let mode = match c.mode.as_str() {
                "translation" => Mode::Translation,
                _ => Mode::Source,
            };
            let got = apply_glossary(&c.text, &c.entries, mode, &c.lang);
            assert_eq!(got, c.expected, "case {}", c.name);
        }
    }
}
