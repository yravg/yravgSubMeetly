# Handoff: ASEAN languages and 30 more industry packs

Roadmap: `docs/roadmap/asean-languages.md` (20 improvements A01-A20). Packs: `docs/roadmap/industry-packs.md`
(section "Scope change"), spec `docs/specs/industry-packs.md`, model `docs/specs/industry-packs.model.md`,
earlier handoff `docs/handoff/industry-packs.md`. Run under mattpo (`/mattpo-mode`), lead = Claude session.
Updated 2026-12-02.

## Owner decisions

- 2026-12-02: 20 ASEAN language improvements, packs for 30 more industries, state of the art, every ASEAN country.
- 2026-12-02: every worker is Antigravity `agy` with model `gemini-4-neon-medium`.
- Industry list and slugs are the lead's proposal (roadmap table); the owner may rename or swap fields.

## Worker registry (Orca run run_92a3cfbb384c)

| Worker | Dispatch | Task | Folder | Checkpoint |
| --- | --- | --- | --- | --- |
| asean-engine | ctx_802c3facbf6d | E1-E6: engine languages, glossary port, packs, draft wiring, language lock, speech prompt | C:/Users/Enrico D. Marlon/orca/workspaces/yraverageSubMeetly/asean-engine | .checkpoints/asean-engine.md in that folder |
| asean-island | ctx_a9a88a426447 | I1-I5: pill languages, meeting field, SEA line breaking, width, glyphs | .../workspaces/yraverageSubMeetly/asean-island | .checkpoints/asean-island.md there |
| packs-1 | ctx_d75a67beba8d | 10 packs: lng-gas ... rail-transit | E:/dev/yraverageSubMeetly | .checkpoints/packs-1.md |
| packs-2 | ctx_96fe71360c27 | 10 packs: automotive-ev ... insurance | E:/dev/yraverageSubMeetly | .checkpoints/packs-2.md |
| packs-3 | ctx_82e9b893fd80 | 10 packs: fintech-payments ... tourism-hospitality | E:/dev/yraverageSubMeetly | .checkpoints/packs-3.md |
| asean-app | ctx_e691161e2a21 | app window and extension lists, lang-detect | E:/dev/yraverageSubMeetly | .checkpoints/asean-app.md |
| asean-research | ctx_95971ea17776 | docs/research/asean-models.md | E:/dev/yraverageSubMeetly | .checkpoints/asean-research.md |

Briefs: `E:\orca\tmp\claude\e82400107c6fe069\b57c0ee9-2ef5-4ecc-be8d-208d1944a673\scratchpad\briefs\spec-*.md`
(scratch; the roadmap holds the same decisions).

## Status

| Step | State | Evidence |
| --- | --- | --- |
| Roadmap, spec scope change, pack validator | done | 1f64767 |
| A05 30 packs (31 with EPCI, 4,107 entries) | done | 0700fd1; `node --test test/industry-packs.test.mjs` 33 pass |
| A01, A02 app window and extension lists, lang-detect | done | 0700fd1; asean-app-langs + lang-detect pass |
| A01, A07, A17, A18, A19 pill | done | merge 64b8ddd (4eec3d0..7b52106); poni-core 669 pass, poni 344 pass (lead run, release, merged tree) |
| A01, A03, A04, A06, A08, A11, A12, A13, A15 engine | done | merge c86a136 (e3ecdd0..22128dd) + lead fixes c56e633 |
| A02 language-list check | done | `test/language-lists.test.mjs` 4 pass |
| Latency (P0) | done | `caption_bench speech_prompt_latency_bench`, RTX 4060 vulkan, large-v3-turbo q5_0, 12 windows: p50 133.6 ms plain vs 136.7 ms with 40-term EPCI prompt (+2.3 %), p95 134.4 vs 139.8 |
| Build and install 1.6.0 | done | `island/dist/Kasi-Setup-1.6.0.exe` 39.0 MB sha256 e179a1c3...7619; registry 1.6.0; live `/packs` 31, `/languages/targets` 20 codes |
| A08 Minutes UI half | done | `src/lib/notes-api.js` (`packAddHeard`, `teachPackCorrection`) + `src/minutes.js` `doApplyCorrection` → `POST /packs/heard`; `test/a08-minutes-heard.test.mjs` 3 pass; bundled in `dist/minutes.js` |
| Restored safe acronyms | done | Added `WHO`, `FAST`, `CAR`, `A*STAR`, `ASEAN` across 8 packs; `test/industry-packs.test.mjs` 33 pass |
| A20 ASEAN benchmark harness & baseline | done | `scripts/bench-asean.py` + `test/bench-asean.test.mjs` 3 pass; 1.6.0 & 1.6.1 baselines under `local/bench-asean/` (`Qwen3-1.7B-GGUF` mean 47.62 chrF++ across 22 pairs; all non-Latin script ratios 1.000) |
| A16 Context-aware translation | done | `translate.rs` (`translate_prompt_with_context`, 80-char fast / 160-char accurate cap), `engine.rs`, `app.rs` (`/draft` + `/translate?prev=&field=`); live p50 967.5 → 1016.7 ms (**+5.1%**, PASS `<= +10%`) |
| A14 ASEAN translation tier (Gemma 3 GGUF) | done (code + catalog) | `translate.rs` (`Model::Gemma3Q`, SentencePiece Unigram GGUF tokenizer, Gemma chat template) + `models.rs` rows `bullerwins/translategemma-4b-it-GGUF` & `aisingapore/Gemma-SEA-LION-v4-4B-VL-GGUF`; live `/models` lists 22 models |
| A10 Specialized ASEAN ASR models | done (code + catalog) | `ggml.rs` (`GGML_SPECS`, per-model repo, `no_timestamps` for PhoWhisper) + `whisper.rs` + `models.rs` rows (`pathumma-whisper-th-large-v3-q5_0`, `thonburian-whisper-th-large-v3-q5_0`, `phowhisper-vi-medium`) |
| A09 Code-switching preservation | done | Live `/translate` with pack field keeps 21/21 (100.0%) verbatim Latin terms across `id, th, ms, tl, vi`, while pack-localized terms (`EVN` → `Tập đoàn Điện lực Việt Nam`) follow pack translations |
| Build and install 1.6.1 | done | `island/dist/Kasi-Setup-1.6.1.exe` 38.8 MB sha256 `c653cbc4823e6e78eed672b3ca4241a1f93513510ade48ae2b7353e75d5014a1`; registry 1.6.1; live `/models` 22, `/packs` 31 |

Lead review findings fixed in c56e633: the echo guard dropped real captions that repeated part of the
previous line (substring rule); the language lock locked on one window (now two agreeing windows).
Worker-side fix E2b: case-only fixes skip all-caps acronyms (WHO, MAS), so packs may carry them again.

## Gate results (merged tree, 2026-12-02, Wave 2 / 1.6.1)

- Engine lib tests: 221 pass (+3 new), 3 fail, all pre-existing environment-only in untouched files
  (`models::a_plain_path...` gets a `\?\` path prefix; two `agent_cli` tests cannot run a .cmd agent in the sandbox).
- clippy `--features vulkan --lib -- -D warnings`: **0 warnings** (also cleared pre-existing `ggml.rs:71` lint).
- Island release tests: `poni-core` 669 pass, `poni` + integration suites pass (0 fail).
- JS: industry-packs, language-lists, glossary, lang-detect, asean-app-langs, no-recorded-data, a08-minutes-heard, bench-asean: **80/80 pass**.
- Live 1.6.1 engine (`127.0.0.1:17865`): `/health` ok (RTX 4060 Vulkan + Qwen3-1.7B), `/models` 22 rows, `/packs` 31 packs; A09 21/21 (100.0%), A16 latency delta +5.1% (PASS `<= +10%`).
- Not run: downloading & live-running the 2.49 GB TranslateGemma/SEA-LION GGUFs or 1.08–1.53 GB Thai/Vietnamese GGML models on FLEURS/FLORES+ (catalog & runtime wired; FLORES+ requires `HF_TOKEN`).

## Known

- Disk: freed `E:\cargo-target\sm-calendar` and `sm-calendar-island` (owner approved 2026-12-02); `E:` now has ~24 GB free and `C:` ~22 GB free.
- Silent Windows install needs `/FORCECLOSEAPPLICATIONS` alongside `/CLOSEAPPLICATIONS` because headless `submeetly-engine.exe` does not respond to RestartManager `WM_CLOSE`.
- The HF cache is a junction to `E:\C-moved\.cache\huggingface`; the installed app keeps models in
  `%LOCALAPPDATA%\yravgSubMeetly\models` (pass that as `HF_HUB_CACHE` to the latency bench, or it downloads).

## Next step

Optional empirical A20 model showdown (now that `E:` has ~24 GB free): download `bullerwins/translategemma-4b-it-GGUF` (or `aisingapore/Gemma-SEA-LION-v4-4B-VL-GGUF`) and Thai/Vietnamese Whisper GGMLs through Settings › Models, set `HF_TOKEN` for `openlanguagedata/flores_plus` (`--source flores`), and compare per-language chrF++ / CER against the recorded `1.6.0`/`1.6.1` Qwen3-1.7B baseline (`local/bench-asean/`).
