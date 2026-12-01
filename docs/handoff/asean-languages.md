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
| Roadmap, spec scope change, pack validator | done | 1f64767; `node --test test/industry-packs.test.mjs` 2 pass, 1 skipped (registry not written yet) |
| A01-A04, A06, A08, A11-A13, A15 engine | in progress | asean-engine |
| A01, A07, A17-A19 island | in progress | asean-island |
| A05 packs (30) | in progress | packs-1..3 |
| A01, A02 app window lists | in progress | asean-app; consistency test `test/language-lists.test.mjs` by the lead after merge |
| Research for A10, A14, A20 | in progress | asean-research |
| Merge, gates, latency before/after, build, install | open | lead |
| Wave 2: A09, A10, A14, A16, A20 | open | |

## Known

- Disk: E: about 1.6 GB free, C: about 14 GB. Worker worktrees are on C:. Rust builds share
  `E:\cargo-target\wpagpu` (release only). Deleting the stale `E:\cargo-target\sm-calendar` (15 GB, last
  used 2026-11-21) was blocked by a hook; it needs the owner's OK.

## Next step

Wait for worker reports; review each diff (spec and standards separately), merge asean-engine and
asean-island into fix/caption-backlog, register the 30 packs in `engine-rs/engine/src/packs.rs`, write
`test/language-lists.test.mjs`, run all gates, measure caption latency, build and install.
