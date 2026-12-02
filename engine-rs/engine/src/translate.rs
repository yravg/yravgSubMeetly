//! Translation LLM on candle: Qwen2.5 Instruct (safetensors) or Qwen3 (q4_k GGUF), greedy,
//! with the exact prompts of `translate_text` / `refine_text` in native/server.py.

use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use candle_core::quantized::gguf_file::{Content, Value as Gv};
use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::quantized_gemma3::ModelWeights as Gemma3Q;
use candle_transformers::models::quantized_qwen3::ModelWeights as Qwen3Q;
use candle_transformers::models::qwen2::{Config, ModelForCausalLM};
use hf_hub::progress::Progress;
use serde_json::{json, Map, Value};
use tokenizers::Tokenizer;

/// The one file a `*-GGUF` repo serves the engine (q4_k_m), or `None` for safetensors repos.
pub fn gguf_file(repo_id: &str) -> Option<String> {
    let name = repo_id.rsplit('/').next()?;
    name.strip_suffix("-GGUF")
        .map(|base| format!("{base}-Q4_K_M.gguf"))
}

/// Download (or find cached) every file `Translator::load` reads for `repo_id`.
pub fn fetch_any(
    cache: &Path,
    repo_id: &str,
    progress: Option<&Progress>,
    finished: &mut dyn FnMut(&Path),
) -> Result<()> {
    if let Some(file) = gguf_file(repo_id) {
        let path = crate::ml::hub_file_with(cache, repo_id, None, &file, progress.cloned())?;
        finished(&path);
    } else {
        fetch_files(cache, repo_id, progress, finished)?;
    }
    Ok(())
}

/// The cached files `Translator::load` reads; weights may be sharded.
pub struct QwenFiles {
    pub config: PathBuf,
    pub tokenizer: PathBuf,
    pub weights: Vec<PathBuf>,
}

/// Download (or find cached) the files of a Qwen repo; `finished` sees each one.
pub fn fetch_files(
    cache: &Path,
    repo_id: &str,
    progress: Option<&Progress>,
    finished: &mut dyn FnMut(&Path),
) -> Result<QwenFiles> {
    let mut fetch = |name: &str| -> Result<PathBuf> {
        let path = crate::ml::hub_file_with(cache, repo_id, None, name, progress.cloned())?;
        finished(&path);
        Ok(path)
    };
    let config = fetch("config.json")?;
    let tokenizer = fetch("tokenizer.json")?;
    // Only a 404 means "not sharded"; a network error must not pick the single-file path.
    let weights = match fetch("model.safetensors.index.json") {
        Ok(index) => {
            let index: Value = serde_json::from_slice(&std::fs::read(index)?)?;
            let mut names: Vec<String> = index["weight_map"]
                .as_object()
                .ok_or_else(|| anyhow!("bad safetensors index"))?
                .values()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
            names.sort();
            names.dedup();
            names.iter().map(|n| fetch(n)).collect::<Result<Vec<_>>>()?
        }
        Err(error) if crate::ml::is_not_found(&error) => vec![fetch("model.safetensors")?],
        Err(error) => return Err(error),
    };
    Ok(QwenFiles {
        config,
        tokenizer,
        weights,
    })
}

/// Measured on the caption bench (docs/roadmap/caption-speed.md): faster than Qwen2.5-0.5B
/// f32 on CPU and 16/20 vs 4/20 on the Indonesian meaning check.
pub const DEFAULT_TRANSLATE_MODEL: &str = "unsloth/Qwen3-1.7B-GGUF";

const LANG_NAMES: [(&str, &str); 27] = [
    ("en", "English"),
    ("zh", "Simplified Chinese"),
    ("ja", "Japanese"),
    ("ko", "Korean"),
    ("de", "German"),
    ("fr", "French"),
    ("es", "Spanish"),
    ("ru", "Russian"),
    ("it", "Italian"),
    ("pt", "Portuguese"),
    ("nl", "Dutch"),
    ("pl", "Polish"),
    ("tr", "Turkish"),
    ("ar", "Arabic"),
    ("hi", "Hindi"),
    ("th", "Thai"),
    ("vi", "Vietnamese"),
    ("id", "Indonesian"),
    ("ms", "Malay"),
    ("tl", "Filipino"),
    ("my", "Burmese"),
    ("km", "Khmer"),
    ("lo", "Lao"),
    ("ta", "Tamil"),
    ("tet", "Tetum"),
    ("uk", "Ukrainian"),
    ("auto", "the source language"),
];

fn lang_name(code: &str) -> &str {
    LANG_NAMES
        .iter()
        .find(|(c, _)| *c == code)
        .map_or(code, |(_, name)| name)
}

/// `_norm_lang`: lower-case, drop region, known codes only.
pub fn norm_lang(value: Option<&str>, fallback: &str) -> String {
    let code = value.unwrap_or("").trim().to_lowercase().replace('_', "-");
    if code.is_empty() {
        return fallback.to_string();
    }
    let base = code.split('-').next().unwrap_or("");
    if code == "fil" || base == "fil" {
        return "tl".to_string();
    }
    for candidate in [code.as_str(), base] {
        if LANG_NAMES.iter().any(|(c, _)| *c == candidate) {
            // Tetum is a translation target only: Whisper does not know it as a spoken language.
            if candidate == "tet" && fallback == "auto" {
                return "auto".to_string();
            }
            return candidate.to_string();
        }
    }
    fallback.to_string()
}

/// Normalize a spoken language code (`tet` becomes `auto`, `fil` becomes `tl`).
pub fn spoken_lang(value: Option<&str>) -> String {
    let code = norm_lang(value, "auto");
    if code == "tet" {
        "auto".to_string()
    } else {
        code
    }
}

fn register_note(tgt: &str) -> Option<&'static str> {
    match tgt {
        "id" => Some("Use standard business Indonesian; keep Bapak/Ibu forms of address."),
        "ms" => Some("Use standard Malaysian Malay (Bahasa Melayu), not Indonesian."),
        "th" => Some("Use polite, neutral business Thai."),
        "vi" => Some("Use natural business Vietnamese with full diacritics."),
        "tl" => Some(
            "Use Filipino as spoken in Philippine offices; technical terms may stay in English.",
        ),
        "km" => Some("Write standard Khmer."),
        "lo" => Some("Write standard Lao."),
        "my" => Some("Write Burmese in Unicode Myanmar script, not Zawgyi."),
        "ta" => Some("Write standard Tamil."),
        "tet" => Some("Write Tetum (Tetun Dili) as used in Timor-Leste."),
        _ => None,
    }
}

fn fast_token_cap(text: &str, tgt: &str) -> usize {
    let base = text.trim().chars().count().clamp(48, 256);
    if matches!(tgt, "th" | "lo" | "km" | "my" | "ta") {
        (base * 3).min(512)
    } else {
        base
    }
}

fn is_han(c: char) -> bool {
    matches!(
        c,
        '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}'
            | '\u{F900}'..='\u{FAFF}'
            | '\u{20000}'..='\u{2FA1F}'
    )
}

fn is_kana(c: char) -> bool {
    matches!(
        c,
        '\u{3040}'..='\u{309F}'
            | '\u{30A0}'..='\u{30FF}'
            | '\u{31F0}'..='\u{31FF}'
            | '\u{FF66}'..='\u{FF9F}'
    )
}

fn char_matches_script(c: char, tgt: &str) -> Option<bool> {
    Some(match tgt {
        "th" => matches!(c, '\u{0E00}'..='\u{0E7F}'),
        "lo" => matches!(c, '\u{0E80}'..='\u{0EFF}'),
        "km" => matches!(c, '\u{1780}'..='\u{17FF}' | '\u{19E0}'..='\u{19FF}'),
        "my" => {
            matches!(c, '\u{1000}'..='\u{109F}' | '\u{A9E0}'..='\u{A9FF}' | '\u{AA60}'..='\u{AA7F}')
        }
        "ta" => matches!(c, '\u{0B80}'..='\u{0BFF}'),
        "zh" => is_han(c),
        "ja" => is_han(c) || is_kana(c),
        "ko" => matches!(
            c,
            '\u{1100}'..='\u{11FF}'
                | '\u{3130}'..='\u{318F}'
                | '\u{A960}'..='\u{A97F}'
                | '\u{AC00}'..='\u{D7AF}'
                | '\u{D7B0}'..='\u{D7FF}'
        ),
        "ar" => matches!(
            c,
            '\u{0600}'..='\u{06FF}'
                | '\u{0750}'..='\u{077F}'
                | '\u{08A0}'..='\u{08FF}'
                | '\u{FB50}'..='\u{FDFF}'
                | '\u{FE70}'..='\u{FEFF}'
        ),
        "hi" => matches!(c, '\u{0900}'..='\u{097F}' | '\u{A8E0}'..='\u{A8FF}'),
        "ru" | "uk" => matches!(
            c,
            '\u{0400}'..='\u{04FF}'
                | '\u{0500}'..='\u{052F}'
                | '\u{2DE0}'..='\u{2DFF}'
                | '\u{A640}'..='\u{A69F}'
        ),
        _ => return None,
    })
}

/// True when at least half of the letters in `text` belong to the expected script for `tgt`.
/// Targets without a distinct non-Latin script check, or texts with no letters, always pass.
pub fn script_ok(text: &str, tgt: &str) -> bool {
    let mut total = 0usize;
    let mut matched = 0usize;
    for c in text.chars() {
        if !c.is_alphabetic() {
            continue;
        }
        let Some(ok) = char_matches_script(c, tgt) else {
            return true;
        };
        total += 1;
        if ok {
            matched += 1;
        }
    }
    total == 0 || matched * 2 >= total
}

/// Run a translation generator and retry once with an explicit script instruction if the first
/// answer comes back in the wrong script. Keep the retry's answer only if it passes `script_ok`.
pub fn translate_with_script_retry<F>(
    system: &str,
    user: &str,
    tgt: &str,
    max_tokens: usize,
    mut generate: F,
) -> Result<String>
where
    F: FnMut(&str, &str, usize) -> Result<String>,
{
    let first = first_line(&generate(system, user, max_tokens)?);
    if script_ok(&first, tgt) {
        return Ok(first);
    }
    let retry_system = format!("{system} Write only in {} script.", lang_name(tgt));
    let retry = first_line(&generate(&retry_system, user, max_tokens)?);
    if script_ok(&retry, tgt) {
        Ok(retry)
    } else {
        Ok(first)
    }
}

/// The sentence that pins the output language. Qwen2.5-0.5B ignores a bare "X → Y" and
/// answers in English for a non-English source, so say what the answer must not be.
fn answer_in(src: &str, tgt: &str) -> String {
    let (to, from) = (lang_name(tgt), lang_name(src));
    let mut avoid = Vec::new();
    if tgt != "en" {
        avoid.push("English");
    }
    if src != "auto" && src != "en" && src != tgt {
        avoid.push(from);
    }
    if avoid.is_empty() {
        format!("Always answer in {to}.")
    } else {
        format!("Always answer in {to}, never in {}.", avoid.join(" or "))
    }
}

/// (system, user, max_tokens) for `/translate`.
pub fn translate_prompt(text: &str, src: &str, tgt: &str, fast: bool) -> (String, String, usize) {
    translate_prompt_with_hints(text, src, tgt, fast, None)
}

/// Build the single-line glossary hint appended to the local LLM system prompt when pack terms
/// appear in the fixed source caption.
pub fn term_hints_line(
    text: &str,
    entries: &[crate::glossary::GlossaryEntry],
    tgt: &str,
) -> Option<String> {
    let found = crate::glossary::terms_in_text(text, entries);
    if found.is_empty() {
        return None;
    }
    let mut keep = Vec::new();
    let mut translate = Vec::new();
    for entry in found {
        if let Some(tr) = crate::glossary::translation_for(&entry.translation, tgt) {
            translate.push((entry.term.as_str(), tr));
        } else {
            keep.push(entry.term.as_str());
        }
    }
    let mut parts = Vec::new();
    if !keep.is_empty() {
        parts.push(format!(
            "Keep these terms exactly as written: {}.",
            keep.join(", ")
        ));
    }
    for (term, tr) in translate {
        parts.push(format!("Translate {term} as {tr}."));
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

/// Max characters of the previous caption line sent as translation context (A16).
/// Fast live captions use a tighter budget (80 chars) so prefill stays within the +10% latency gate.
const MAX_PREV_CONTEXT_CHARS: usize = 160;
const MAX_PREV_CONTEXT_CHARS_FAST: usize = 80;

/// Normalize and bound the previous caption line used as translation context (A16).
pub fn clean_prev_context(prev: Option<&str>) -> Option<String> {
    clean_prev_context_with_limit(prev, MAX_PREV_CONTEXT_CHARS)
}

fn clean_prev_context_with_limit(prev: Option<&str>, limit: usize) -> Option<String> {
    let raw = prev?;
    let collapsed: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        return None;
    }
    let count = collapsed.chars().count();
    if count <= limit {
        return Some(collapsed);
    }
    // Keep the tail of the previous line (closest pronoun/entity antecedents).
    let skip = count - limit;
    let tail: String = collapsed.chars().skip(skip).collect();
    let trimmed = tail.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// (system, user, max_tokens) for `/translate` with optional glossary term hints.
pub fn translate_prompt_with_hints(
    text: &str,
    src: &str,
    tgt: &str,
    fast: bool,
    hints: Option<&str>,
) -> (String, String, usize) {
    translate_prompt_with_context(text, src, tgt, fast, hints, None)
}

/// (system, user, max_tokens) for `/translate` with optional glossary term hints and previous
/// caption line context (A16).
pub fn translate_prompt_with_context(
    text: &str,
    src: &str,
    tgt: &str,
    fast: bool,
    hints: Option<&str>,
    prev: Option<&str>,
) -> (String, String, usize) {
    let answer = answer_in(src, tgt);
    let mut system = if fast {
        format!(
            "You translate {} subtitles into {}. {answer} Output ONLY the {} translation, concise.",
            lang_name(src),
            lang_name(tgt),
            lang_name(tgt)
        )
    } else {
        format!(
            "You are a professional subtitle translator. Translate the user's text from {} to {}. {answer} Keep it natural and concise, preserve meaning and tone. \
             Output ONLY the translation — no notes, no quotes, no explanations.",
            lang_name(src),
            lang_name(tgt)
        )
    };
    if let Some(note) = register_note(tgt) {
        system.push(' ');
        system.push_str(note);
    }
    if let Some(h) = hints.map(str::trim).filter(|s| !s.is_empty()) {
        system.push(' ');
        system.push_str(h);
    }
    let prev_limit = if fast {
        MAX_PREV_CONTEXT_CHARS_FAST
    } else {
        MAX_PREV_CONTEXT_CHARS
    };
    if let Some(p) = clean_prev_context_with_limit(prev, prev_limit) {
        system.push_str(" Context (do not translate): ");
        system.push_str(&p);
    }
    if fast {
        (system, text.trim().to_string(), fast_token_cap(text, tgt))
    } else {
        (system, text.to_string(), 256)
    }
}

/// (system, user) for `/translate_refine`.
pub fn refine_prompt(text: &str, draft: &str, src: &str, tgt: &str) -> (String, String) {
    (
        format!(
            "You are a professional live subtitle translator (like smart-glasses captioning). \
             The speaker finished an utterance in {}. A draft translation was shown while they were \
             still speaking. Now produce the final, semantically accurate translation in {}. Fix \
             incomplete phrasing, wrong guesses, and word order. Keep it concise and natural. Output \
             ONLY the corrected translation — no notes.",
            lang_name(src),
            lang_name(tgt)
        ),
        format!(
            "Complete source:\n{text}\n\nDraft translation (may be incomplete or wrong):\n{}\n\nFinal translation:",
            if draft.is_empty() { "(none)" } else { draft }
        ),
    )
}

/// Gemma 3 chat template for one system + one user turn (TranslateGemma / Gemma SEA-LION).
pub fn gemma_chat_prompt(system: &str, user: &str) -> String {
    if system.trim().is_empty() {
        format!("<bos><start_of_turn>user\n{user}<end_of_turn>\n<start_of_turn>model\n")
    } else {
        format!("<bos><start_of_turn>user\n{system}\n\n{user}<end_of_turn>\n<start_of_turn>model\n")
    }
}

/// Gemma 3 chat template for a system prompt and conversation turns.
pub fn gemma_chat_prompt_turns(system: &str, turns: &[(String, String)]) -> String {
    let mut prompt = String::from("<bos>");
    let mut sys_pending = !system.trim().is_empty();
    for (role, content) in turns {
        let gemma_role = if role == "assistant" { "model" } else { "user" };
        prompt.push_str(&format!("<start_of_turn>{gemma_role}\n"));
        if sys_pending && gemma_role == "user" {
            prompt.push_str(system);
            prompt.push_str("\n\n");
            sys_pending = false;
        }
        prompt.push_str(content);
        prompt.push_str("<end_of_turn>\n");
    }
    if sys_pending {
        prompt.push_str(&format!("<start_of_turn>user\n{system}<end_of_turn>\n"));
    }
    prompt.push_str("<start_of_turn>model\n");
    prompt
}

/// Qwen2.5 chat template for one system + one user turn, generation prompt on.
pub fn chat_prompt(system: &str, user: &str) -> String {
    format!(
        "<|im_start|>system\n{system}<|im_end|>\n<|im_start|>user\n{user}<|im_end|>\n<|im_start|>assistant\n"
    )
}

/// Qwen2.5 chat template for a system prompt and a conversation (`user` / `assistant` turns).
pub fn chat_prompt_turns(system: &str, turns: &[(String, String)]) -> String {
    let mut prompt = format!("<|im_start|>system\n{system}<|im_end|>\n");
    for (role, content) in turns {
        prompt.push_str(&format!("<|im_start|>{role}\n{content}<|im_end|>\n"));
    }
    prompt.push_str("<|im_start|>assistant\n");
    prompt
}

/// The part of `decoded` not yet sent. A token can end mid-character; that tail is held
/// back (it decodes to U+FFFD) until the next token completes it.
pub fn fresh_piece(decoded: &str, sent: usize) -> &str {
    let ready = decoded.strip_suffix('\u{FFFD}').unwrap_or(decoded);
    ready.get(sent..).unwrap_or("")
}

/// First line of the trimmed output, like the oracle.
pub fn first_line(out: &str) -> String {
    out.trim()
        .split('\n')
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}

/// Qwen2/Qwen3 pre-tokenizer split (the `Split` regex of their tokenizer.json).
const QWEN_SPLIT: &str = r"(?i:'s|'t|'re|'ve|'m|'ll|'d)|[^\r\n\p{L}\p{N}]?\p{L}+|\p{N}| ?[^\s\p{L}\p{N}]+[\r\n]*|\s*[\r\n]+|\s+(?!\S)|\s+";

fn gguf_strings<'a>(content: &'a Content, key: &str) -> Result<Vec<&'a str>> {
    let Some(value) = content.metadata.get(key) else {
        bail!("gguf has no {key}");
    };
    value
        .to_vec()?
        .iter()
        .map(|v| {
            v.to_string()
                .map(String::as_str)
                .map_err(|e| anyhow!("{e}"))
        })
        .collect()
}

/// Build a SentencePiece Unigram `Tokenizer` from GGUF `"llama"` metadata (used by Gemma 3 GGUFs).
fn build_unigram_gguf_tokenizer(
    tokens: &[&str],
    scores: &[f64],
    types: &[i32],
    unk_id: u32,
    add_space_prefix: bool,
) -> Result<Tokenizer> {
    let vocab: Vec<Value> = tokens
        .iter()
        .enumerate()
        .map(|(id, t)| {
            let score = scores.get(id).copied().unwrap_or(0.0);
            json!([t, score])
        })
        .collect();
    let added: Vec<Value> = tokens
        .iter()
        .enumerate()
        .filter(|(id, _)| matches!(types.get(*id), Some(3 | 4)))
        .map(|(id, t)| {
            json!({"id": id, "content": t, "single_word": false, "lstrip": false,
                   "rstrip": false, "normalized": false, "special": types[id] == 3})
        })
        .collect();
    let prepend = if add_space_prefix { "always" } else { "never" };
    let spec = json!({
        "version": "1.0",
        "added_tokens": added,
        "normalizer": null,
        "pre_tokenizer": {
            "type": "Metaspace",
            "replacement": "\u{2581}",
            "prepend_scheme": prepend,
            "split": true,
        },
        "post_processor": null,
        "decoder": {
            "type": "Sequence",
            "decoders": [
                {"type": "Replace", "pattern": {"String": "\u{2581}"}, "content": " "},
                {"type": "ByteFallback"},
                {"type": "Fuse"},
            ]
        },
        "model": {
            "type": "Unigram",
            "vocab": vocab,
            "unk_id": unk_id,
            "byte_fallback": true,
        },
    });
    spec.to_string()
        .parse()
        .map_err(|e| anyhow!("gguf unigram tokenizer: {e}"))
}

/// The tokenizer.json equivalent of a GGUF's `tokenizer.ggml.*` (`gpt2` BPE for Qwen3, or
/// `llama` SentencePiece Unigram for Gemma 3): GGUF repos ship no tokenizer.json, so it is
/// rebuilt the way llama.cpp reads it.
pub fn gguf_tokenizer(content: &Content) -> Result<Tokenizer> {
    let model = content
        .metadata
        .get("tokenizer.ggml.model")
        .and_then(|v| v.to_string().ok())
        .map(String::as_str);
    let tokens = gguf_strings(content, "tokenizer.ggml.tokens")?;
    let types: Vec<i32> = match content.metadata.get("tokenizer.ggml.token_type") {
        Some(Gv::Array(values)) => values.iter().map(|v| v.to_i32().unwrap_or(1)).collect(),
        _ => vec![1; tokens.len()],
    };
    if model == Some("llama") {
        let scores: Vec<f64> = match content.metadata.get("tokenizer.ggml.scores") {
            Some(Gv::Array(values)) => values
                .iter()
                .map(|v| v.to_f32().map(f64::from).unwrap_or(0.0))
                .collect(),
            _ => vec![0.0; tokens.len()],
        };
        let unk_id = content
            .metadata
            .get("tokenizer.ggml.unknown_token_id")
            .and_then(|v| v.to_u32().ok())
            .unwrap_or(3);
        let add_space_prefix = content
            .metadata
            .get("tokenizer.ggml.add_space_prefix")
            .and_then(|v| v.to_bool().ok())
            .unwrap_or(false);
        return build_unigram_gguf_tokenizer(&tokens, &scores, &types, unk_id, add_space_prefix);
    }
    if model != Some("gpt2") {
        bail!("unsupported gguf tokenizer {model:?}");
    }
    let merges = gguf_strings(content, "tokenizer.ggml.merges")?;
    let vocab: Map<String, Value> = tokens
        .iter()
        .enumerate()
        .map(|(id, t)| (t.to_string(), json!(id)))
        .collect();
    // Control (3) and user-defined (4) tokens are matched whole, never split.
    let added: Vec<Value> = tokens
        .iter()
        .enumerate()
        .filter(|(id, _)| matches!(types.get(*id), Some(3 | 4)))
        .map(|(id, t)| {
            json!({"id": id, "content": t, "single_word": false, "lstrip": false,
                   "rstrip": false, "normalized": false, "special": types[id] == 3})
        })
        .collect();
    let byte_level = json!({"type": "ByteLevel", "add_prefix_space": false,
                            "trim_offsets": false, "use_regex": false});
    let spec = json!({
        "version": "1.0",
        "added_tokens": added,
        "normalizer": {"type": "NFC"},
        "pre_tokenizer": {"type": "Sequence", "pretokenizers": [
            {"type": "Split", "pattern": {"Regex": QWEN_SPLIT}, "behavior": "Isolated", "invert": false},
            byte_level,
        ]},
        "post_processor": null,
        "decoder": byte_level,
        "model": {"type": "BPE", "dropout": null, "unk_token": null,
                  "continuing_subword_prefix": "", "end_of_word_suffix": "",
                  "fuse_unk": false, "byte_fallback": false, "ignore_merges": false,
                  "vocab": vocab, "merges": merges},
    });
    spec.to_string()
        .parse()
        .map_err(|e| anyhow!("gguf tokenizer: {e}"))
}

enum Model {
    Qwen2(ModelForCausalLM),
    /// Qwen3 answers after an empty think block (its non-thinking mode).
    Qwen3Q(Qwen3Q),
    /// Gemma 3 quantized GGUF (TranslateGemma 4B, Gemma SEA-LION v4 4B).
    Gemma3Q(Gemma3Q),
}

pub struct Translator {
    pub repo_id: String,
    model: Model,
    tokenizer: Tokenizer,
    device: Device,
    stops: Vec<u32>,
}

fn stop_ids(tokenizer: &Tokenizer) -> Vec<u32> {
    ["<|im_end|>", "<|endoftext|>", "<end_of_turn>", "<eos>"]
        .iter()
        .filter_map(|t| tokenizer.token_to_id(t))
        .collect()
}

impl Translator {
    pub fn load(repo_id: &str, device: Device, cache: &Path) -> Result<Self> {
        if let Some(file) = gguf_file(repo_id) {
            let path = crate::ml::hub_file_with(cache, repo_id, None, &file, None)?;
            let mut reader = std::fs::File::open(&path)?;
            let content = Content::read(&mut reader).map_err(|e| anyhow!("{e}"))?;
            let tokenizer = gguf_tokenizer(&content)?;
            let arch = content
                .metadata
                .get("general.architecture")
                .and_then(|v| v.to_string().ok())
                .map(String::as_str);
            let model = match arch {
                Some("gemma3") => {
                    Model::Gemma3Q(Gemma3Q::from_gguf(content, &mut reader, &device)?)
                }
                _ => Model::Qwen3Q(Qwen3Q::from_gguf(content, &mut reader, &device)?),
            };
            return Ok(Self {
                repo_id: repo_id.to_string(),
                model,
                stops: stop_ids(&tokenizer),
                tokenizer,
                device,
            });
        }
        let files = fetch_files(cache, repo_id, None, &mut |_| {})?;
        let config: Config =
            serde_json::from_slice(&std::fs::read(files.config)?).context("qwen config")?;
        let tokenizer = Tokenizer::from_file(files.tokenizer).map_err(|e| anyhow!("{e}"))?;
        let weights = files.weights;
        let dtype = if device.is_cpu() {
            DType::F32
        } else {
            DType::BF16
        };
        // SAFETY: the hub cache files are not modified while mapped.
        let vb = unsafe { VarBuilder::from_mmaped_safetensors(&weights, dtype, &device)? };
        let model = ModelForCausalLM::new(&config, vb)?;
        Ok(Self {
            repo_id: repo_id.to_string(),
            model: Model::Qwen2(model),
            stops: stop_ids(&tokenizer),
            tokenizer,
            device,
        })
    }

    fn format_prompt(&self, system: &str, user: &str) -> String {
        match self.model {
            Model::Gemma3Q(_) => gemma_chat_prompt(system, user),
            Model::Qwen2(_) | Model::Qwen3Q(_) => chat_prompt(system, user),
        }
    }

    fn format_turns(&self, system: &str, turns: &[(String, String)]) -> String {
        match self.model {
            Model::Gemma3Q(_) => gemma_chat_prompt_turns(system, turns),
            Model::Qwen2(_) | Model::Qwen3Q(_) => chat_prompt_turns(system, turns),
        }
    }

    /// Greedy generation (MLX `generate` default is temperature 0).
    pub fn generate(&mut self, system: &str, user: &str, max_tokens: usize) -> Result<String> {
        let mut text = String::new();
        let prompt = self.format_prompt(system, user);
        self.run(&prompt, max_tokens, &mut |decoded| {
            text = decoded.to_string();
            true
        })?;
        Ok(text)
    }

    /// `translate`, also counting the tokens generated (for the speed test, `bench.rs`).
    pub fn translate_counted(
        &mut self,
        text: &str,
        src: &str,
        tgt: &str,
        fast: bool,
    ) -> Result<(String, usize)> {
        let (system, user, max_tokens) = translate_prompt(text, src, tgt, fast);
        let mut answer = String::new();
        let mut tokens = 0usize;
        let prompt = self.format_prompt(&system, &user);
        self.run(&prompt, max_tokens, &mut |decoded| {
            answer = decoded.to_string();
            tokens += 1;
            true
        })?;
        Ok((first_line(&answer), tokens))
    }

    /// Greedy chat answer, piece by piece. `on_piece` returns false to stop (client gone).
    pub fn chat_stream(
        &mut self,
        system: &str,
        turns: &[(String, String)],
        max_tokens: usize,
        on_piece: &mut dyn FnMut(&str) -> bool,
    ) -> Result<()> {
        let mut sent = 0;
        let prompt = self.format_turns(system, turns);
        self.run(&prompt, max_tokens, &mut |decoded| {
            let piece = fresh_piece(decoded, sent);
            if piece.is_empty() {
                return true;
            }
            sent += piece.len();
            on_piece(piece)
        })
    }

    /// Generates until a stop token, `max_tokens`, or `seen` returns false; `seen` gets the
    /// whole answer decoded so far after each token.
    fn run(
        &mut self,
        prompt: &str,
        max_tokens: usize,
        seen: &mut dyn FnMut(&str) -> bool,
    ) -> Result<()> {
        let prompt = match self.model {
            Model::Qwen2(_) | Model::Gemma3Q(_) => prompt.to_string(),
            Model::Qwen3Q(_) => format!("{prompt}<think>\n\n</think>\n\n"),
        };
        let ids = self
            .tokenizer
            .encode(prompt, false)
            .map_err(|e| anyhow!("{e}"))?
            .get_ids()
            .to_vec();
        match &mut self.model {
            Model::Qwen2(m) => m.clear_kv_cache(),
            Model::Qwen3Q(m) => m.clear_kv_cache(),
            // Gemma3Q resets its KV cache automatically whenever `index_pos == 0`.
            Model::Gemma3Q(_) => {}
        }
        let mut out: Vec<u32> = Vec::new();
        let mut input = ids.clone();
        let mut offset = 0;
        for _ in 0..max_tokens {
            let tensor = Tensor::new(input.as_slice(), &self.device)?.unsqueeze(0)?;
            let logits = match &mut self.model {
                Model::Qwen2(m) => m.forward(&tensor, offset)?,
                Model::Qwen3Q(m) => m.forward(&tensor, offset)?,
                Model::Gemma3Q(m) => m.forward(&tensor, offset)?,
            };
            // (1, 1, vocab) for Qwen2, (1, vocab) for quantized Qwen3 / Gemma3.
            let logits = logits.flatten_all()?.to_dtype(DType::F32)?;
            let next = logits.argmax(0)?.to_scalar::<u32>()?;
            offset += input.len();
            if self.stops.contains(&next) {
                break;
            }
            out.push(next);
            input = vec![next];
            let decoded = self
                .tokenizer
                .decode(&out, true)
                .map_err(|e| anyhow!("{e}"))?;
            if !seen(&decoded) {
                return Ok(());
            }
        }
        Ok(())
    }

    pub fn translate(&mut self, text: &str, src: &str, tgt: &str, fast: bool) -> Result<String> {
        self.translate_with_context(text, src, tgt, fast, None, None)
    }

    pub fn translate_with_hints(
        &mut self,
        text: &str,
        src: &str,
        tgt: &str,
        fast: bool,
        hints: Option<&str>,
    ) -> Result<String> {
        self.translate_with_context(text, src, tgt, fast, hints, None)
    }

    pub fn translate_with_context(
        &mut self,
        text: &str,
        src: &str,
        tgt: &str,
        fast: bool,
        hints: Option<&str>,
        prev: Option<&str>,
    ) -> Result<String> {
        let (system, user, max_tokens) =
            translate_prompt_with_context(text, src, tgt, fast, hints, prev);
        translate_with_script_retry(&system, &user, tgt, max_tokens, |sys, usr, max| {
            self.generate(sys, usr, max)
        })
    }

    pub fn refine(&mut self, text: &str, draft: &str, src: &str, tgt: &str) -> Result<String> {
        let (system, user) = refine_prompt(text, draft, src, tgt);
        Ok(first_line(&self.generate(&system, &user, 256)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gguf_repos_name_their_q4_k_m_file() {
        assert_eq!(
            gguf_file("unsloth/Qwen3-1.7B-GGUF").as_deref(),
            Some("Qwen3-1.7B-Q4_K_M.gguf")
        );
        assert_eq!(gguf_file("Qwen/Qwen2.5-0.5B-Instruct"), None);
    }

    #[test]
    fn prompts_match_the_oracle_text() {
        assert_eq!(norm_lang(Some("en-US"), "en"), "en");
        assert_eq!(norm_lang(Some("ZH_hans"), "en"), "zh");
        assert_eq!(norm_lang(Some("xx"), "auto"), "auto");
        assert_eq!(norm_lang(None, "en"), "en");
        let (system, user, max) = translate_prompt("hello", "en", "ja", true);
        assert_eq!(
            system,
            "You translate English subtitles into Japanese. Always answer in Japanese, never in English. Output ONLY the Japanese translation, concise."
        );
        assert_eq!((user.as_str(), max), ("hello", 48));
        // A live caption is never cut: the whole sentence goes in and the cap grows with it.
        let long = "word ".repeat(40);
        let (_, user, max) = translate_prompt(&long, "en", "id", true);
        assert_eq!((user.as_str(), max), (long.trim(), 199));
        assert_eq!(translate_prompt(&"w".repeat(900), "en", "id", true).2, 256);
        let (system, _, max) = translate_prompt("hi", "auto", "id", false);
        assert!(system.starts_with(
            "You are a professional subtitle translator. Translate the user's text from the source language to Indonesian. Always answer in Indonesian, never in English. Keep it natural"
        ));
        assert_eq!(max, 256);
        let (_, user) = refine_prompt("full", "", "en", "de");
        assert_eq!(
            user,
            "Complete source:\nfull\n\nDraft translation (may be incomplete or wrong):\n(none)\n\nFinal translation:"
        );
        assert_eq!(first_line("  Halo dunia\nnote: x "), "Halo dunia");
    }

    #[test]
    fn a_chat_prompt_keeps_the_turns_in_order_and_ends_open_for_the_answer() {
        let turns = vec![
            ("user".to_string(), "Hi".to_string()),
            ("assistant".to_string(), "Hello".to_string()),
            ("user".to_string(), "Open actions?".to_string()),
        ];
        assert_eq!(
            chat_prompt_turns("You are Tide.", &turns),
            "<|im_start|>system\nYou are Tide.<|im_end|>\n<|im_start|>user\nHi<|im_end|>\n\
             <|im_start|>assistant\nHello<|im_end|>\n<|im_start|>user\nOpen actions?<|im_end|>\n\
             <|im_start|>assistant\n"
        );
    }

    #[test]
    fn a_half_decoded_character_waits_for_its_last_byte() {
        assert_eq!(fresh_piece("You own 4", 0), "You own 4");
        assert_eq!(fresh_piece("You own 4 open", 9), " open");
        // "é" cut after its first byte decodes to U+FFFD: nothing new yet.
        assert_eq!(fresh_piece("caf\u{FFFD}", 3), "");
        assert_eq!(fresh_piece("café", 3), "é");
        assert_eq!(fresh_piece("abc", 9), "");
    }

    #[test]
    fn every_prompt_names_the_target_language_and_forbids_the_usual_wrong_answer() {
        let names = [
            ("id", "Indonesian"),
            ("zh", "Simplified Chinese"),
            ("ja", "Japanese"),
            ("ko", "Korean"),
            ("de", "German"),
            ("fr", "French"),
            ("es", "Spanish"),
            ("ar", "Arabic"),
            ("ru", "Russian"),
            ("th", "Thai"),
            ("vi", "Vietnamese"),
            ("nl", "Dutch"),
        ];
        for (code, name) in names {
            assert_eq!(norm_lang(Some(code), "en"), code);
            for fast in [true, false] {
                // German speech to `code`: the answer must not fall back to English.
                let (system, _, _) = translate_prompt("Hallo", "de", code, fast);
                let wants = if code == "de" {
                    format!("Always answer in {name}, never in English.")
                } else {
                    format!("Always answer in {name}, never in English or German.")
                };
                assert!(system.contains(&wants), "{code} fast={fast}: {system}");
                assert!(!system.contains('\n') && !system.contains("  "), "{system}");
            }
        }
        // English target: nothing forbids English.
        let (system, _, _) = translate_prompt("Hallo", "de", "en", true);
        assert!(
            system.contains("Always answer in English, never in German."),
            "{system}"
        );
        let (system, _, _) = translate_prompt("hi", "auto", "en", true);
        assert!(system.contains("Always answer in English."), "{system}");
    }

    #[test]
    fn asean_codes_fil_alias_and_tetum_target_only() {
        for (code, name) in [
            ("ms", "Malay"),
            ("tl", "Filipino"),
            ("my", "Burmese"),
            ("km", "Khmer"),
            ("lo", "Lao"),
            ("ta", "Tamil"),
            ("tet", "Tetum"),
        ] {
            assert_eq!(norm_lang(Some(code), "en"), code);
            assert_eq!(lang_name(code), name);
        }
        assert_eq!(norm_lang(Some("fil"), "en"), "tl");
        assert_eq!(norm_lang(Some("fil-PH"), "auto"), "tl");
        assert_eq!(norm_lang(Some("FIL_ph"), "en"), "tl");
        // Tetum is target-only: as a spoken language it becomes auto.
        assert_eq!(norm_lang(Some("tet"), "en"), "tet");
        assert_eq!(norm_lang(Some("tet"), "auto"), "auto");
        assert_eq!(spoken_lang(Some("tet")), "auto");
        assert_eq!(spoken_lang(Some("fil-PH")), "tl");
        assert_eq!(spoken_lang(Some("ms")), "ms");
    }

    #[test]
    fn register_lines_are_appended_for_asean_targets() {
        let cases = [
            (
                "id",
                "Use standard business Indonesian; keep Bapak/Ibu forms of address.",
            ),
            (
                "ms",
                "Use standard Malaysian Malay (Bahasa Melayu), not Indonesian.",
            ),
            ("th", "Use polite, neutral business Thai."),
            ("vi", "Use natural business Vietnamese with full diacritics."),
            (
                "tl",
                "Use Filipino as spoken in Philippine offices; technical terms may stay in English.",
            ),
            ("km", "Write standard Khmer."),
            ("lo", "Write standard Lao."),
            (
                "my",
                "Write Burmese in Unicode Myanmar script, not Zawgyi.",
            ),
            ("ta", "Write standard Tamil."),
            ("tet", "Write Tetum (Tetun Dili) as used in Timor-Leste."),
        ];
        for (tgt, want) in cases {
            for fast in [true, false] {
                let (system, _, _) = translate_prompt("Good morning.", "en", tgt, fast);
                assert!(system.ends_with(want), "{tgt} fast={fast}: {system}");
                assert!(!system.contains('\n') && !system.contains("  "), "{system}");
            }
        }
    }

    #[test]
    fn multi_token_scripts_triple_the_fast_cap_up_to_512() {
        for tgt in ["th", "lo", "km", "my", "ta"] {
            assert_eq!(translate_prompt("hello", "en", tgt, true).2, 144);
            assert_eq!(translate_prompt(&"a".repeat(100), "en", tgt, true).2, 300);
            assert_eq!(translate_prompt(&"a".repeat(200), "en", tgt, true).2, 512);
            assert_eq!(translate_prompt(&"a".repeat(900), "en", tgt, true).2, 512);
        }
        assert_eq!(translate_prompt("hello", "en", "ms", true).2, 48);
        assert_eq!(translate_prompt(&"a".repeat(900), "en", "ms", true).2, 256);
    }

    #[test]
    fn script_ok_checks_expected_script_ratio() {
        assert!(script_ok("สวัสดีครับ", "th"));
        assert!(!script_ok("Hello world", "th"));
        assert!(script_ok("SIMOPS สวัสดีครับทุกท่าน", "th"));
        assert!(script_ok("ສະບາຍດີ", "lo"));
        assert!(!script_ok("Sabaidee", "lo"));
        assert!(script_ok("សួស្តី", "km"));
        assert!(script_ok("မင်္ဂလာပါ", "my"));
        assert!(script_ok("வணக்கம்", "ta"));
        assert!(script_ok("你好世界", "zh"));
        assert!(script_ok("こんにちは世界", "ja"));
        assert!(script_ok("안녕하세요", "ko"));
        assert!(script_ok("مرحبا", "ar"));
        assert!(script_ok("नमस्ते", "hi"));
        assert!(script_ok("Привет", "ru"));
        assert!(script_ok("Привіт", "uk"));
        // Latin-script or unchecked targets always pass, as do numbers/empty strings.
        assert!(script_ok("Selamat pagi", "id"));
        assert!(script_ok("12345!", "th"));
        assert!(script_ok("", "th"));
    }

    #[test]
    fn wrong_script_answer_is_retried_once_and_kept_only_when_it_passes() {
        // Passes on first try -> called once.
        let mut calls = Vec::new();
        let out = translate_with_script_retry("sys", "hi", "th", 64, |sys, _, _| {
            calls.push(sys.to_string());
            Ok("สวัสดี".to_string())
        })
        .unwrap();
        assert_eq!(out, "สวัสดี");
        assert_eq!(calls.len(), 1);

        // Fails first, retry passes -> keep retry and verify retry prompt.
        let mut calls = Vec::new();
        let out = translate_with_script_retry("sys", "hi", "th", 64, |sys, _, _| {
            calls.push(sys.to_string());
            if calls.len() == 1 {
                Ok("Sawasdee".to_string())
            } else {
                Ok("สวัสดี".to_string())
            }
        })
        .unwrap();
        assert_eq!(out, "สวัสดี");
        assert_eq!(calls.len(), 2);
        assert!(
            calls[1].ends_with("Write only in Thai script."),
            "{}",
            calls[1]
        );

        // Fails first, retry also fails -> keep first.
        let mut calls = 0;
        let out = translate_with_script_retry("sys", "hi", "my", 64, |_, _, _| {
            calls += 1;
            Ok(if calls == 1 { "Mingalaba" } else { "Hello" }.to_string())
        })
        .unwrap();
        assert_eq!(out, "Mingalaba");
        assert_eq!(calls, 2);
    }

    #[test]
    fn term_hints_line_formats_keep_and_translate_instructions() {
        use crate::glossary::GlossaryEntry;
        let entries = vec![
            GlossaryEntry {
                term: "SIMOPS".into(),
                heard: vec!["sim ops".into()],
                translation: String::new(),
            },
            GlossaryEntry {
                term: "PTTEP".into(),
                heard: vec![],
                translation: String::new(),
            },
            GlossaryEntry {
                term: "wellhead".into(),
                heard: vec![],
                translation: "id:kepala sumur|th:หัวหลุม".into(),
            },
            GlossaryEntry {
                term: "RFSU".into(),
                heard: vec![],
                translation: String::new(),
            },
        ];
        // No matching terms -> None.
        assert_eq!(
            term_hints_line("Good morning everyone.", &entries, "id"),
            None
        );

        // Keep-only + target-language translation form.
        let hint =
            term_hints_line("PTTEP approved SIMOPS at the wellhead.", &entries, "id").unwrap();
        assert_eq!(
            hint,
            "Keep these terms exactly as written: SIMOPS, PTTEP. Translate wellhead as kepala sumur."
        );

        // Target without a per-language form falls back to keep-as-written.
        let hint_vi = term_hints_line("Check the wellhead for SIMOPS.", &entries, "vi").unwrap();
        assert_eq!(
            hint_vi,
            "Keep these terms exactly as written: SIMOPS, wellhead."
        );

        // Attached to translate_prompt_with_hints without newlines or double spaces.
        let (system, _, _) =
            translate_prompt_with_hints("Check wellhead", "en", "th", true, Some(&hint));
        assert!(system.ends_with(&hint), "{system}");
        assert!(!system.contains('\n') && !system.contains("  "), "{system}");
    }

    #[test]
    fn context_prompt_appends_bounded_prev_line_and_skips_empty() {
        let (sys_none, user_none, _) = translate_prompt_with_context(
            "We will replace it tonight.",
            "en",
            "id",
            true,
            None,
            None,
        );
        let (sys_ws, _, _) = translate_prompt_with_context(
            "We will replace it tonight.",
            "en",
            "id",
            true,
            None,
            Some("   \n\t  "),
        );
        assert_eq!(sys_none, sys_ws);
        assert_eq!(user_none, "We will replace it tonight.");

        let (sys_ctx, user_ctx, _) = translate_prompt_with_context(
            "We will replace it tonight.",
            "en",
            "id",
            true,
            Some("Keep these terms exactly as written: SIMOPS."),
            Some("The offshore compressor\n tripped on high pressure."),
        );
        assert_eq!(user_ctx, "We will replace it tonight.");
        assert!(sys_ctx.contains("Keep these terms exactly as written: SIMOPS."));
        assert!(sys_ctx.contains(
            "Context (do not translate): The offshore compressor tripped on high pressure."
        ));
        assert!(!sys_ctx.contains('\n'));

        let long_prev = "a ".repeat(150) + "compressor valve";
        let bounded = clean_prev_context(Some(&long_prev)).unwrap();
        assert!(bounded.chars().count() <= MAX_PREV_CONTEXT_CHARS);
        assert!(bounded.ends_with("compressor valve"));

        let (sys_fast, _, _) =
            translate_prompt_with_context("Replace it.", "en", "id", true, None, Some(&long_prev));
        let ctx_part = sys_fast
            .split("Context (do not translate): ")
            .nth(1)
            .unwrap();
        assert!(ctx_part.chars().count() <= MAX_PREV_CONTEXT_CHARS_FAST);
    }

    #[test]
    fn gemma3_gguf_names_template_and_unigram_tokenizer_work() {
        assert_eq!(
            gguf_file("bullerwins/translategemma-4b-it-GGUF").as_deref(),
            Some("translategemma-4b-it-Q4_K_M.gguf")
        );
        assert_eq!(
            gguf_file("aisingapore/Gemma-SEA-LION-v4-4B-VL-GGUF").as_deref(),
            Some("Gemma-SEA-LION-v4-4B-VL-Q4_K_M.gguf")
        );
        let prompt = gemma_chat_prompt("Translate to Thai.", "Check the valve.");
        assert_eq!(
            prompt,
            "<bos><start_of_turn>user\nTranslate to Thai.\n\nCheck the valve.<end_of_turn>\n<start_of_turn>model\n"
        );
        let turns = vec![
            ("user".into(), "Hello".into()),
            ("assistant".into(), "Hi".into()),
            ("user".into(), "Next".into()),
        ];
        let tp = gemma_chat_prompt_turns("Sys", &turns);
        assert!(tp.starts_with("<bos><start_of_turn>user\nSys\n\nHello<end_of_turn>\n"));
        assert!(tp.contains("<start_of_turn>model\nHi<end_of_turn>\n"));
        assert!(tp.ends_with("<start_of_turn>user\nNext<end_of_turn>\n<start_of_turn>model\n"));

        // Minimal SentencePiece Unigram tokenizer with byte fallback + Gemma control tokens.
        let mut tokens: Vec<String> = vec![
            "<pad>".into(),
            "<eos>".into(),
            "<bos>".into(),
            "<unk>".into(),
            "<start_of_turn>".into(),
            "<end_of_turn>".into(),
            "\u{2581}hello".into(),
            "hello".into(),
            "\u{2581}world".into(),
            "\u{2581}".into(),
        ];
        let mut types: Vec<i32> = vec![3, 3, 3, 2, 3, 3, 1, 1, 1, 1];
        for b in 0u8..=255 {
            tokens.push(format!("<0x{b:02X}>"));
            types.push(6);
        }
        let scores = vec![-1.0; tokens.len()];
        let refs: Vec<&str> = tokens.iter().map(String::as_str).collect();
        let tok = build_unigram_gguf_tokenizer(&refs, &scores, &types, 3, false).unwrap();
        let stops = stop_ids(&tok);
        assert!(stops.contains(&1)); // <eos>
        assert!(stops.contains(&5)); // <end_of_turn>
        let enc = tok.encode("<bos>hello world สวัสดี", false).unwrap();
        assert_eq!(enc.get_ids()[0], 2); // <bos>
        let dec = tok.decode(enc.get_ids(), true).unwrap();
        assert_eq!(dec, "hello world สวัสดี");
    }
}
