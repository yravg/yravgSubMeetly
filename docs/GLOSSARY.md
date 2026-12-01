# Glossary

User concepts and what they mean in this project. A code name that differs is given after "Code:".

- **Captions**: live text of what is said, shown on the pill and the subtitle overlay.
- **Window**: about 4 seconds of audio sent to the engine as one request. Code: `/draft`, `post_draft_with`.
- **Refine**: live parallel translation, replaced by a better translation when the phrase ends.
  Code: `Settings::refine_captions`, "Live refine (parallel)". On the Aa strip since 2026-12-01.
- **Aa strip**: the quick caption controls under the pill (Captions, Auto, Translate, Spoken, Into, Refine).
  Code: `pill/quick_captions.rs`.
- **Spoken language**: the language the speech model listens for; "Auto-detect" lets it guess.
  Code: `source_lang`, `srcLang`.
- **Translate into**: the caption translation's language; any supported language. Code: `target_lang`, `tgtLang`.
- **Glossary**: the owner's list of terms with the ways they are misheard, applied in Minutes.
  Code: `src/lib/glossary.js`, CSV `term,heard_as,translation`.
- **Heard as**: a wrong spelling the speech model produces for a term ("sim ops" for SIMOPS).
- **Industry pack**: a built-in glossary for one meeting field. First: `epci-offshore`.
  Code: `engine-rs/engine/packs/*.csv`.
- **Meeting field**: the owner's choice of industry pack (General = none). Planned setting.
- **Speech prompt**: vocabulary given to the speech model before it hears a window (Whisper's initial prompt).
- **EPCI**: Engineering, Procurement, Construction and Installation; the owner's main meeting field
  (offshore oil and gas platforms and pipelines).
- **Test set**: public talk clips with reference text, used to measure caption accuracy. Kept in `local/`.
- **Keyword recall**: the share of pack terms in the reference that the caption got right.
- **Demo media**: audio or video allowed in the repository: `test/samples/cc0/`, island test voices, add-on sounds.
