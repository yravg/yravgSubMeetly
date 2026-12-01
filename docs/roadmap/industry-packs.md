# Industry packs: captions that know the field's words

Owner request (2026-12-01): meetings are mostly EPCI offshore oil and gas (PTTEP contracts,
wellhead platforms, pipelines, brownfield). Live English captions miss or garble the jargon.
Make the engine learn per industry, the way Granola, Read.ai and similar tools appear to.

## What the engine does today (checked 2026-12-01)

- Installed engine: whisper.cpp, `ggml/whisper-large-v3-turbo-q5_0` on the RTX 4060 (Vulkan),
  `engine_mode: accurate`. The model is not the weak point.
- `engine-rs/engine/src/ggml.rs` `transcribe`: greedy (`best_of: 1`), `set_no_context(true)`,
  **no initial prompt**. Each ~4 s window is heard alone, with no previous text and no vocabulary.
- `engine-rs/engine/src/whisper.rs` (Candle path): decoder prompt is only `[sot, lang, task]`;
  its own comment says "no conditioning on previous text".
- Language `auto` is detected again for **every** window. A short window of accented English can be
  detected as another language. The shared `/ui-prefs` on the laptop had `srcLang: "ja"`
  (2026-12-01), which forces Japanese decoding on English speech.
- The glossary (`src/lib/glossary.js`, CSV `term,heard_as,translation`) exists, but only for the
  Minutes register after the meeting. The live island path and the translator never see it.

## What the leading tools do (research summary)

- **Vocabulary biasing at decode time, not retraining.** Deepgram Nova-3 "keyterm prompting"
  (claims up to 90% keyword recall), AssemblyAI `keyterms_prompt` (up to 1,000 terms), Read.ai
  "Custom Vocabulary", Granola "custom terms" in Settings › Language. All are soft biases.
- **Whisper equivalent:** the initial prompt (`<|startofprev|>` + text before the task tokens).
  whisper-rs 0.16 has `FullParams::set_initial_prompt`. Prompting carries vocabulary and style,
  not instructions. Budget is about 224 tokens.
- **Context from the meeting:** calendar title and attendee names are the cheapest vocabulary.
- **LLM correction after ASR** (generative error correction) with a glossary in the prompt gives
  gains in jargon domains (aviation, surgery studies). We already run Qwen3-1.7B for translation.
- **Fine-tuning** (LoRA on Whisper) needs hours of the owner's own labelled audio. Only worth it
  after the steps below are measured.

## Gap list

1. No vocabulary reaches the speech model.
2. No previous-text context across 4 s windows.
3. Per-window language detection.
4. Glossary corrections are not applied live and do not reach the translator.
5. Corrections the owner makes are not kept as "learning".
6. No test set to measure jargon accuracy.

## Steps (each with observable acceptance)

- **S0 Test set first.** 10 to 20 short clips of real EPCI meeting audio (owner's own, kept local,
  never committed) with corrected reference text. Script reports WER and keyword recall
  (share of pack terms heard correctly) and per-window latency.
  Acceptance: one baseline number for today's engine.
- **S1 Prompt the speech model.** `/draft` (and file jobs) accept a vocabulary prompt; whisper.cpp
  gets `set_initial_prompt`, Candle gets `<|startofprev|>` tokens. Prompt = top pack terms +
  meeting title words + the previous caption line (last ~30 words). Drop a line that only repeats
  the prompt (prompt-echo guard, same place as the made-up-line filter).
  Acceptance: keyword recall up, WER not worse, latency within +10% on the RTX 4060.
- **S2 Packs in the engine.** Built-in packs embedded with `include_str!` from
  `engine-rs/engine/packs/*.csv` (first: `epci-offshore.csv`), plus the owner's own glossary.
  Settings › Speech › "Meeting field": General, EPCI offshore oil and gas, more later.
  Acceptance: switching the field changes the prompt on the next window, no restart.
- **S3 Live glossary correction.** Port `applyGlossary` to Rust (poni-core) and apply `heard_as`
  fixes to each caption before translation and before it is stored.
  Acceptance: golden test equal to the JS output on the same inputs.
- **S4 Translator keeps the terms.** Translation prompt lists the pack terms found in the line:
  keep them as written, or use the `translation` column.
  Acceptance: terms survive en→id/th translation in the test set.
- **S5 Learning loop.** "Apply correction" in Minutes and edits in the captions window add the
  heard form to the owner's glossary for that field. Next meeting uses it. This is the
  "trained log" per industry without retraining.
  Acceptance: a correction made once is fixed live in the next session.
- **S6 Lock language per session.** When Spoken language is Auto, detect once on the first speech
  windows, then keep it for the session (a re-detect only after a long silence).
  Acceptance: no language flips in the test set.
- **S7 (later, only if S1-S6 are not enough)** LoRA fine-tune of large-v3-turbo on the owner's
  corrected meetings, converted to ggml.

Order: S0, S6, S1, S2, S3, S4, S5. S7 is a separate decision.

## Owner answers (2026-12-01)

- No meeting recordings. The test set comes from public talks, seminars and podcasts
  (`docs/test-set.md`), kept in `local/`, never committed.
- The pack covers every EPCI phase: engineering, procurement, fabrication, transport and
  installation, hook-up and commissioning (144 terms).
- Translation target: any language.

Spec, model and decision: `docs/specs/industry-packs.md`, `docs/specs/industry-packs.model.md`,
`docs/adr/0001-bias-speech-with-prompts-not-fine-tuning.md`. Local tickets: `.scratch/industry-packs/issues/`.

## Scope change (owner, 2026-12-02): 30 more fields

The owner asked for packs for 30 more industries now, before EPCI is measured, together with ASEAN
language work (`docs/roadmap/asean-languages.md`). Each pack follows the EPCI rules and adds the ASEAN
countries' own regulators, state firms, programmes and standards for that field. Slugs and names
(proposal; the owner may rename or swap fields):

| Slug | Field |
| --- | --- |
| lng-gas | LNG and gas processing |
| refining-petrochem | Refining and petrochemicals |
| mining | Mining and minerals processing |
| power-grid | Power generation, transmission and distribution |
| renewables | Renewable energy and storage |
| construction | Building and civil construction |
| maritime-ports | Shipping, shipbuilding and ports |
| logistics | Logistics, freight and supply chain |
| aviation | Aviation, airlines and airports |
| rail-transit | Rail and urban transit |
| automotive-ev | Automotive and EV manufacturing |
| semiconductors | Semiconductors and electronics manufacturing |
| manufacturing | Factory operations, lean and automation |
| plantation-agri | Palm oil, plantations and agriculture |
| food-beverage | Food and beverage processing |
| textiles-garments | Textiles, garments and footwear |
| pharma | Pharmaceuticals and life sciences |
| healthcare | Hospitals and clinical care |
| banking | Banking and Islamic finance |
| insurance | Insurance and takaful |
| fintech-payments | Fintech and digital payments |
| telecom | Telecommunications |
| software-it | Software, cloud and IT services |
| cybersecurity | Cybersecurity |
| legal-compliance | Legal, contracts and compliance |
| public-procurement | Government and public procurement |
| education | Education and training |
| real-estate | Real estate and property development |
| retail-ecommerce | Retail and e-commerce |
| tourism-hospitality | Tourism and hospitality |

Next candidates, not built: ESG and sustainability, accounting and audit, media and broadcasting,
fisheries and aquaculture, water utilities, chemicals, HR and workforce.

Pack format stays `term,heard_as,translation`. The translation cell may now hold per-language forms,
`id:<text>|th:<text>`; a plain value still means "any target language" and an empty one means
"keep the term as written". Every pack is checked by `test/industry-packs.test.mjs`.

Placement change: the heard-as fix and the language lock run in the engine (shared by the pill,
the app window and the extension), not in poni-core as S3 first said.
