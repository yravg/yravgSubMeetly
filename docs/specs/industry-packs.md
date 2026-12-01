# Spec: industry packs for live captions

Status: proposal (mattpo spec-and-tickets playbook, 2026-12-01). Roadmap: `docs/roadmap/industry-packs.md`.
Glossary: `docs/GLOSSARY.md`. Domain model: `docs/specs/industry-packs.model.md`.
Decision record: `docs/adr/0001-bias-speech-with-prompts-not-fine-tuning.md`. Test set: `docs/test-set.md`.

## Problem statement

The owner's meetings are mostly EPCI offshore oil and gas: engineering, procurement, fabrication,
transport and installation, hook-up and commissioning, and the contract work around them.
Live English captions miss or garble the field's words: acronyms (HUC, RFSU, SIMOPS, TQ),
place names (Zawtika, Bongkot) and compound terms (J-tube, load-out). The translation then carries
the wrong word into every target language. Granola, Read.ai and similar tools get these words right
because they bias recognition with a vocabulary list.

## Solution

The owner picks a meeting field (for example "EPCI offshore oil and gas"). The field's pack gives the
speech model its key terms, plus the meeting's own context (calendar title, the last caption line),
on every window. After recognition, the pack's "heard as" spellings are fixed in the caption before
translation, and the translator keeps the field's terms as written. Corrections the owner makes are
added to the owner's own pack, so the next meeting is better.

## User stories

1. As a meeting attendee, I see "SIMOPS" and "J-tube" in the caption, not "sim ops" and "jay tube".
2. As a meeting attendee, I pick the meeting field once, and it stays for every later meeting.
3. As a meeting attendee, I switch the field during captions and the next window uses it.
4. As a meeting attendee reading the translation in any target language, field terms stay as written.
5. As a meeting attendee, a word I correct in Minutes is right in the next meeting's captions.
6. As a meeting attendee speaking accented English, captions do not flip to another language mid-meeting.
7. As the owner, I turn Refine on or off from the Aa strip without opening Settings (built 2026-12-01).
8. As the owner, nothing recorded or downloaded on my laptop reaches GitHub (built 2026-12-01).

## Implementation decisions

- Packs are CSV in the existing glossary format (`term,heard_as,translation`): one format for built-in
  packs, the owner's pack and the Minutes glossary import.
- Built-in packs ship inside the engine; the owner's pack lives with the owner's data, never in the repo.
- The speech prompt holds vocabulary only: top pack terms, meeting title words, the last caption line,
  inside the speech model's prompt budget (about 224 tokens).
- A caption that only repeats the prompt is dropped (same rule family as the made-up-line filter).
- With Spoken language "Auto", the language is detected on the first speech of a session and kept.
- The heard-as fix runs once, in the engine's draft path, before translation and storage; every client
  (pill, app window, extension) gets it. (Changed 2026-12-02 from poni-core.)
- The session language lock also lives in the engine; `/draft` returns the `language` it used.
- 31 built-in packs (EPCI plus 30 fields, owner 2026-12-02). A translation cell may hold
  per-language forms `id:...|th:...`; plain = any target; empty = keep as written.
- Fine-tuning the speech model is out of this spec (ADR 0001).

## Testing decisions

- Highest seam: the engine's draft endpoint, given a test-set clip and a field, returns the caption.
  Measured as word error rate and keyword recall against reference text, plus latency per window.
- Test set: public offshore talks and seminars (`docs/test-set.md`). Audio and references stay in
  `local/` and are never committed.
- Heard-as fix: golden test, the Rust result equals `applyGlossary` in `src/lib/glossary.js`.
- Prompt builder: unit tests for budget, order and the prompt-echo guard.

## Out of scope

- Fine-tuning or LoRA training of the speech model.
- Cloud speech services' own keyterm features (the cloud path keeps working as it is).
- Speaker diarization.

## Further notes

Research sources are listed in the roadmap. Vendor accuracy claims (Deepgram, AssemblyAI) are their
own numbers; only the test set decides for this engine.
