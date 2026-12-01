# Handoff: industry packs

Roadmap: `docs/roadmap/industry-packs.md`. Spec: `docs/specs/industry-packs.md`.
Model: `docs/specs/industry-packs.model.md`. ADR: `docs/adr/0001-bias-speech-with-prompts-not-fine-tuning.md`.
Glossary: `docs/GLOSSARY.md`. Test set rules: `docs/test-set.md`. Tickets (local): `.scratch/industry-packs/issues/01..06`.
Updated 2026-12-01. Run under mattpo (`/mattpo:mattpo-mode`, spec-and-tickets playbook).

| Step | State | Evidence |
| --- | --- | --- |
| Research and gap list | done | roadmap |
| EPCI pack data | done | `engine-rs/engine/packs/epci-offshore.csv`, 144 entries, `parseCsv` 0 errors |
| Refine switch on Aa strip | done | `island/crates/poni/src/pill/quick_captions.rs`; `cargo test -p poni --bin poni quick_captions` 9/9 (dirty tree) |
| Kasi 1.5.1 built and installed | done | `island/dist/Kasi-Setup-1.5.1.exe` sha256 840ddeba…7cbf; installed 1.5.1 (registry), app running, engine `/health` ok on vulkan |
| Repo guard for recorded data | done | `.gitignore` media + `local/`; `node --test test/no-recorded-data.test.mjs` 2/2 |
| 01 test set + baseline | open | next |
| 02 lock session language | done | engine LangLock, two agreeing windows (c56e633); see asean-languages handoff |
| 03 speech prompt | done | speech_prompt.rs + ggml initial prompt, +2.3 % latency (asean-languages handoff) |
| 04 meeting field setting | done | 31 packs, Settings › Speech › Meeting field, /ui-prefs field |
| 05 live heard-as fix | done | engine glossary.rs, golden parity with glossary.js (50 cases) |
| 06 learning loop | engine half done | `POST /packs/heard`; the Minutes "Apply correction" hook is still open |

Known:
- Build: `npm` shim on PATH is broken (kimi-desktop); use `node esbuild.config.mjs`. Engine build needs `LIBCLANG_PATH=E:/tools/libclang`, `VULKAN_SDK=E:\VulkanSDK`. `build-installer.ps1` under PowerShell 5.1 stops on cargo stderr; run its steps from Bash.
- D: drive is not mounted; Rust builds used `E:\cargo-target\sm-calendar-island` (E: about 7 GB free).
- Committed and pushed to main as c24ddce (2026-12-01).

Next step: ticket 01 (test set and baseline, now folded into ASEAN A20), then the Minutes correction hook for ticket 06.
ASEAN work and the 30 more packs: `docs/handoff/asean-languages.md`.
