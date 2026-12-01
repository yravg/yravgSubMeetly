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
| Wave 2: A09, A10, A14, A16, A20 | open | research in `docs/research/asean-models.md` |

Lead review findings fixed in c56e633: the echo guard dropped real captions that repeated part of the
previous line (substring rule); the language lock locked on one window (now two agreeing windows).
Worker-side fix E2b: case-only fixes skip all-caps acronyms (WHO, MAS), so packs may carry them again.

## Gate results (merged tree, 2026-12-02)

- Engine lib tests: 218 pass, 3 fail, all environment-only and in files this work did not touch
  (`models::a_plain_path...` gets a `\?\` path prefix; two `agent_cli` tests cannot run a .cmd agent in the sandbox).
- Engine HTTP goldens: 94 of 102 pass; the 8 failing are /notes goldens older than this work (notes code untouched).
- clippy `-D warnings`: one old lint left at `ggml.rs:71` (2026-11-21 code); none from this work.
- JS: industry-packs, language-lists, glossary, lang-detect, asean-app-langs, no-recorded-data: 74 pass.
- Not run: full `npm test` suite (browser harness tests need the python3 shim), live caption on real audio
  with a field picked, the Meeting field row clicked on screen.

## Known

- Disk: E: about 0.5 GB free, C: about 13 GB. Deleting the stale `E:\cargo-target\sm-calendar`
  (15 GB, last used 2026-11-21) was blocked by a hook; it needs the owner's OK.
- The HF cache is a junction to `E:\C-moved\.cache\huggingface`; the installed app keeps models in
  `%LOCALAPPDATA%\yravgSubMeetly\models` (pass that as `HF_HUB_CACHE` to the latency bench, or it downloads).
- Removed acronyms that the E2b rule now makes safe (WHO, CAR, MAS, FAST, A*STAR, ...) can be added back.

## Next step

Wave 2, A20 first: a local benchmark (FLEURS speech subsets, FLORES+ devtest with an HF token) per ASEAN
language with results under `local/bench-asean/`, then A14 (TranslateGemma 4B as an ASEAN translation
tier), A10 (Thai and Vietnamese speech models), A16 (previous line as translation context).
