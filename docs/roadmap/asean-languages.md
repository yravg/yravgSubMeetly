# Roadmap: ASEAN language quality for captions and translation

Owner ask (2026-12-02): 20 improvements so captions and translation work at state-of-the-art quality
in every ASEAN country, plus industry term packs for 30 more fields (packs: `industry-packs.md`).
Run under mattpo. Handoff: `docs/handoff/asean-languages.md`. Spec for packs: `docs/specs/industry-packs.md`.

## Countries and languages

ASEAN has 11 members since Timor-Leste joined (October 2025).

| Country | Spoken in meetings | Code(s) |
| --- | --- | --- |
| Brunei | Malay, English | ms, en |
| Cambodia | Khmer | km |
| Indonesia | Indonesian | id |
| Laos | Lao | lo |
| Malaysia | Malay, English, Chinese, Tamil | ms, en, zh, ta |
| Myanmar | Burmese | my |
| Philippines | Filipino, English (Taglish) | tl (Whisper's code; `fil` is accepted as an alias), en |
| Singapore | English, Chinese, Malay, Tamil | en, zh, ms, ta |
| Thailand | Thai | th |
| Timor-Leste | Tetum, Portuguese | tet (translate-into only: no speech model knows it), pt |
| Vietnam | Vietnamese | vi |

## What the product does today (read 2026-12-02, revision 1b77a9a)

Seven separate language lists disagree (engine `translate.rs` LANG_NAMES 20, `app.rs` TARGET_LANGS 11,
`providers.rs` names, island `poni-core/src/capture.rs` LANGS 12, `src/lib/registry.js` SOURCE_LANGS 20 and
TARGET_LANGS 11, `src/minutes-dock.js` 9, `src/sidepanel.js` CAPTION_LANGS 12).

- ms, tl, my, km, lo, ta and tet are missing from every caption picker.
- Engine `norm_lang` turns an unknown spoken code into `auto` and an unknown target into `en`, silently.
- Whisper itself knows id, ms, th, vi, tl, my, km, lo, ta, zh, en and pt.
- No script-aware text handling: the Windows overlay wraps with GDI `DT_WORDBREAK` (spaces only), so Thai,
  Lao, Khmer and Burmese lines do not wrap at word boundaries; pill widths count code points.
- Translation: Qwen3-1.7B q4 (default) or OPUS-MT pairs (en-id, id-en, en-zh, zh-en, ja-en). No model in the
  catalog is chosen for Khmer, Lao, Burmese, Tagalog or Malay.
- No benchmark for any ASEAN language except a 20-sentence Indonesian meaning check.

## The 20 improvements

Acceptance is what a test or a measurement shows. "Wave" says when it is built.

| # | Improvement | Acceptance | Wave |
| --- | --- | --- | --- |
| A01 | All ASEAN languages selectable: spoken id, ms, th, vi, tl, my, km, lo, ta, zh, en, pt; translate into the same plus tet | Each code reaches `/draft` unchanged; Malay target returns Malay, not English | 1 |
| A02 | No silent fallback: every picker's code is known to the engine | `test/language-lists.test.mjs` fails when a code is added to one list only | 1 |
| A03 | Spoken language locked per session when Auto (no mid-meeting flips, fewer id/ms swaps) | Unit test on the lock state machine; `/draft` returns `language` | 1 |
| A04 | Speech prompt: field terms + previous caption line, with prompt-echo guard (industry ticket 03) | Unit tests for budget, order, echo guard; latency measured before/after | 1 |
| A05 | 30 more industry packs with each ASEAN country's regulators, state firms and standards | `test/industry-packs.test.mjs` passes for every pack | 1 |
| A06 | Heard-as fix on live captions, in the engine, before translation (industry ticket 05) | Rust golden test equals `applyGlossary` | 1 |
| A07 | Meeting field picker on the pill's Settings, shared with the app through `/ui-prefs` (ticket 04) | Switching the field changes the next window's prompt with no restart | 1 |
| A08 | Corrections teach the owner's pack (ticket 06, engine half: `POST /packs/heard`) | A heard form posted once is fixed in the next caption | 1 |
| A09 | Code-switching kept: English jargon stays in Latin script inside Thai, Indonesian, Tagalog captions (prompt carries English terms) | Test-set check after A04 | 2 |
| A10 | Language-specialised speech models where they beat large-v3-turbo (for example Thai, Vietnamese fine-tunes) as catalog rows | FLEURS WER per language better than the default on this laptop | 2 |
| A11 | Term-aware translation: terms found in the line are kept as written, or use the pack's form for that language | Unit test on the prompt; terms survive into th and id | 1 |
| A12 | Output-script check: a Thai, Khmer, Lao, Burmese, Tamil or Chinese target that comes back in the wrong script is retried once | Unit test with a stubbed model | 1 |
| A13 | Per-language translation forms in packs (`id:...|th:...`), same rule in JS and Rust | Golden test both sides | 1 |
| A14 | ASEAN translation model tier (candidates: Hy-MT1.5-1.8B, TranslateGemma, SEA-LION, Sailor2) | FLORES chrF per pair better than Qwen3-1.7B at similar latency | 2 |
| A15 | Meeting register per target language: polite business register (Thai polite particles kept neutral, Indonesian Bapak/Ibu, Vietnamese anh/chị kept) | Prompt unit test; reviewed samples | 1 |
| A16 | Context-aware translation: the previous line goes with the current one, so pronouns and terms stay consistent | Unit test on the prompt; latency within +10% | 2 |
| A17 | Line breaking for Thai, Lao, Khmer, Burmese on the Windows overlay (system ICU word breaks) | Unit test: a long Thai line wraps between words | 1 |
| A18 | Caption width by script, not code points, on the pill | Unit test on the width estimate | 1 |
| A19 | Glyphs present: Thai, Lao, Khmer, Burmese, Tamil render on the pill and overlay (Windows fallback fonts) | Rendered once with `poni --render` or a screenshot of the overlay | 1 |
| A20 | ASEAN benchmark: FLEURS (speech, WER/CER) and FLORES-200 (translation, chrF) subsets per language, local only, results per engine revision | One results file per run under `local/bench-asean/`; baseline recorded | 2 |

## Order

1. Wave 1, in parallel: engine (A01-A04, A06, A08, A11-A13, A15), island (A01 lists, A07, A17-A19),
   app window lists (A01, A02), pack data (A05), model research (input to A10, A14).
2. Merge, run every gate, measure caption latency before/after (P0 rule), build, install.
3. Wave 2: benchmark harness and baseline (A20), then A10, A14, A16 and A09 against it.

## Open questions

- Which of the candidate ASEAN models are licensed for this product and run on candle (research in wave 1).
- Tetum quality: no open speech model; translation into Tetum is offered but unmeasured until A20.
- A country setting (defaults for spoken languages and id/ms) was considered; the session lock (A03) and
  explicit spoken language cover it for now.
