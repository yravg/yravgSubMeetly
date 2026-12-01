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
| 02 lock session language | open | |
| 03 speech prompt | open | |
| 04 meeting field setting | open | |
| 05 live heard-as fix | open | |
| 06 learning loop | open | |

Known:
- Build: `npm` shim on PATH is broken (kimi-desktop); use `node esbuild.config.mjs`. Engine build needs `LIBCLANG_PATH=E:/tools/libclang`, `VULKAN_SDK=E:\VulkanSDK`. `build-installer.ps1` under PowerShell 5.1 stops on cargo stderr; run its steps from Bash.
- D: drive is not mounted; Rust builds used `E:\cargo-target\sm-calendar-island` (E: about 7 GB free).
- Branch `fix/caption-backlog` holds uncommitted work from an earlier session plus this work. Nothing committed.

Next step: ticket 01, collect public EPCI talk clips into `local/test-set/` and record the baseline.
