//! The spoken and the target language, kept in one place: the engine's
//! `/ui-prefs` (`srcLang`, `tgtLang`), which the extension and the web app
//! read too. The island reads it with every poll, writes it when the person
//! changes a language, and keeps its own settings as the offline fallback.

use crate::capture::{target_langs, LANGS};
use serde_json::Value;

/// What `/ui-prefs` holds; `None` = not set (or a code this island cannot offer).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct LangPrefs {
    pub src: Option<String>,
    pub tgt: Option<String>,
    pub field: Option<String>,
}

fn known(code: &str, with_auto: bool) -> Option<String> {
    let code = code.trim().to_ascii_lowercase();
    let ok = if with_auto {
        code == "auto" || LANGS.iter().any(|(c, _)| *c == code)
    } else {
        target_langs().any(|(c, _)| c == code)
    };
    ok.then_some(code)
}

/// The languages and meeting field in a `GET /ui-prefs` body.
pub fn parse(body: &str) -> LangPrefs {
    let v: Option<Value> = serde_json::from_str(body).ok();
    let get = |key: &str, auto: bool| v.as_ref()?.pointer(&format!("/prefs/{key}"))?.as_str().and_then(|s| known(s, auto));
    let field = v.as_ref().and_then(|v| v.pointer("/prefs/field")).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    LangPrefs { src: get("srcLang", true), tgt: get("tgtLang", false), field }
}

/// The `POST /ui-prefs` body that says both languages. The engine ignores a `tgtLang` of "auto" (and
/// anything it cannot name), so a key the island cannot vouch for is left out, not sent.
pub fn patch_body(src: &str, tgt: &str) -> String {
    patch_body_with_field(src, tgt, "")
}

/// The `POST /ui-prefs` body that says both languages and (when non-empty) the meeting `field`.
pub fn patch_body_with_field(src: &str, tgt: &str, field: &str) -> String {
    let mut body = serde_json::Map::new();
    if let Some(s) = known(src, true) {
        body.insert("srcLang".into(), s.into());
    }
    if let Some(t) = known(tgt, false) {
        body.insert("tgtLang".into(), t.into());
    }
    let f = field.trim();
    if !f.is_empty() {
        body.insert("field".into(), f.into());
    }
    Value::Object(body).to_string()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Nothing,
    /// The engine's word wins: set these (only the ones that differ).
    Adopt { src: Option<String>, tgt: Option<String>, field: Option<String> },
    /// The engine has none yet: tell it ours.
    Push,
}

/// Remembers what the engine said last, so a reply from before the person's
/// own change (the poll was already in flight) is not mistaken for a change.
#[derive(Debug, Default)]
pub struct Sync {
    seen: Option<LangPrefs>,
    pushed: bool,
}

impl Sync {
    /// `engine`: what the last poll read. `src`/`tgt`/`field`: the island's own settings.
    pub fn on_engine(&mut self, engine: &LangPrefs, src: &str, tgt: &str, field: &str) -> Step {
        if *engine == LangPrefs::default() {
            // Once a run: an engine that refuses the keys (an older one) is not asked every 2.5 s.
            return if std::mem::replace(&mut self.pushed, true) { Step::Nothing } else { Step::Push };
        }
        if self.seen.as_ref() == Some(engine) {
            return Step::Nothing;
        }
        self.seen = Some(engine.clone());
        let differs = |e: &Option<String>, own: &str| e.clone().filter(|e| e != own);
        let (s, t, f) = (differs(&engine.src, src), differs(&engine.tgt, tgt), differs(&engine.field, field));
        if s.is_none() && t.is_none() && f.is_none() {
            Step::Nothing
        } else {
            Step::Adopt { src: s, tgt: t, field: f }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn engine(src: Option<&str>, tgt: Option<&str>) -> LangPrefs {
        LangPrefs { src: src.map(Into::into), tgt: tgt.map(Into::into), field: None }
    }

    fn engine_with_field(src: Option<&str>, tgt: Option<&str>, field: Option<&str>) -> LangPrefs {
        LangPrefs { src: src.map(Into::into), tgt: tgt.map(Into::into), field: field.map(Into::into) }
    }

    #[test]
    fn the_prefs_body_gives_the_languages_the_island_can_offer() {
        assert_eq!(parse(r#"{"prefs":{"theme":"auto","srcLang":"de","tgtLang":"en"}}"#), engine(Some("de"), Some("en")));
        assert_eq!(parse(r#"{"prefs":{"srcLang":"AUTO","tgtLang":"auto"}}"#), engine(Some("auto"), None), "the target is never auto");
        assert_eq!(parse(r#"{"prefs":{"srcLang":"xx","tgtLang":7}}"#), LangPrefs::default());
        assert_eq!(parse(r#"{"prefs":{"theme":"dark"}}"#), LangPrefs::default(), "an older engine");
        assert_eq!(parse("not json"), LangPrefs::default());
        for code in ["ms", "tl", "my", "km", "lo", "ta", "pt"] {
            let body = format!(r#"{{"prefs":{{"srcLang":"{code}","tgtLang":"{code}"}}}}"#);
            assert_eq!(parse(&body), engine(Some(code), Some(code)), "ASEAN code {code} accepted in both directions");
        }
        assert_eq!(parse(r#"{"prefs":{"srcLang":"tet","tgtLang":"tet"}}"#), engine(None, Some("tet")), "tet is target-only");
        assert_eq!(
            parse(r#"{"prefs":{"srcLang":"en","tgtLang":"id","field":"epci-offshore"}}"#),
            engine_with_field(Some("en"), Some("id"), Some("epci-offshore"))
        );
    }

    #[test]
    fn the_patch_names_both_keys() {
        let v: Value = serde_json::from_str(&patch_body("de", "id")).unwrap();
        assert_eq!((v["srcLang"].as_str(), v["tgtLang"].as_str()), (Some("de"), Some("id")));
        let vf: Value = serde_json::from_str(&patch_body_with_field("en", "id", "epci-offshore")).unwrap();
        assert_eq!(vf, json!({ "srcLang": "en", "tgtLang": "id", "field": "epci-offshore" }));
    }

    #[test]
    fn a_target_of_auto_or_an_unknown_code_is_never_sent() {
        let v = |s, t| serde_json::from_str::<Value>(&patch_body(s, t)).unwrap();
        assert_eq!(v("auto", "auto"), json!({ "srcLang": "auto" }), "auto is a spoken language only");
        assert_eq!(v("de", " ID "), json!({ "srcLang": "de", "tgtLang": "id" }), "codes go out trimmed and lower case");
        assert_eq!(v("xx", ""), json!({}));
    }

    #[test]
    fn an_engine_with_no_languages_is_told_ours_once() {
        let mut s = Sync::default();
        assert_eq!(s.on_engine(&LangPrefs::default(), "de", "en", "general"), Step::Push);
        assert_eq!(s.on_engine(&LangPrefs::default(), "de", "en", "general"), Step::Nothing, "an engine that refuses is not asked every poll");
    }

    #[test]
    fn the_engines_word_wins_at_the_start() {
        let mut s = Sync::default();
        assert_eq!(
            s.on_engine(&engine_with_field(Some("de"), Some("id"), Some("epci-offshore")), "auto", "en", "general"),
            Step::Adopt { src: Some("de".into()), tgt: Some("id".into()), field: Some("epci-offshore".into()) }
        );
        // Same answer again: nothing to do.
        assert_eq!(s.on_engine(&engine_with_field(Some("de"), Some("id"), Some("epci-offshore")), "de", "id", "epci-offshore"), Step::Nothing);
    }

    #[test]
    fn only_what_differs_is_adopted() {
        let mut s = Sync::default();
        assert_eq!(s.on_engine(&engine(Some("de"), Some("en")), "auto", "en", "general"), Step::Adopt { src: Some("de".into()), tgt: None, field: None });
        assert_eq!(s.on_engine(&engine(Some("de"), Some("en")), "de", "en", "general"), Step::Nothing);
        assert_eq!(Sync::default().on_engine(&engine(Some("de"), Some("en")), "de", "en", "general"), Step::Nothing);
    }

    #[test]
    fn a_late_reply_from_before_the_persons_change_does_not_undo_it() {
        let mut s = Sync::default();
        assert_eq!(s.on_engine(&engine(Some("de"), Some("en")), "de", "en", "general"), Step::Nothing);
        // The person picks Indonesian; a poll already in flight still says English.
        assert_eq!(s.on_engine(&engine(Some("de"), Some("en")), "de", "id", "general"), Step::Nothing);
        // The web app changes it later: that is adopted.
        assert_eq!(s.on_engine(&engine(Some("de"), Some("ja")), "de", "id", "general"), Step::Adopt { src: None, tgt: Some("ja".into()), field: None });
    }
}
