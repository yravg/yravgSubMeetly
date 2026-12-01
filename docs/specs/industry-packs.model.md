# Domain model: industry packs

Spec: `docs/specs/industry-packs.md`.

## Things and identity

- **Pack**: identified by a slug (`epci-offshore`). Kind: built-in (ships with the engine, read only)
  or owner (one per field, editable, stored with the owner's data).
- **Entry**: identified by its term, case-insensitive, inside one pack. Fields: term, heard-as
  spellings, optional translation (plain, or per language `id:...|th:...`).
- **Meeting field**: the owner's choice of one built-in pack (or General = none). One per computer,
  shared by the island and the app.
- **Speech prompt**: built per window from the field's pack, the owner's pack for that field, the
  meeting title and the last caption line.
- **Session language**: the spoken language for one captions session.

## Relationships

- A meeting field selects one built-in pack and one owner pack with the same slug.
- An entry in the owner pack wins over the same term in the built-in pack.
- A correction made in Minutes adds a heard-as spelling to the owner pack of the active field.

## States and transitions

Session language (Spoken language "Auto"):
`unknown` → first window with speech → `locked(lang)` → silence longer than the re-detect gap → `unknown`.
A fixed Spoken language is `locked(lang)` from the start and never re-detects.

Meeting field: `General` ⇄ any pack. A change applies from the next window; captions do not restart.

## Invariants

- A heard-as spelling maps to exactly one term across the active packs.
- A heard-as spelling is never a plain English word whose fix would change meaning
  (for example "mega", "hand over"). Plural forms are not mapped to singular.
- The speech prompt never exceeds the model's prompt budget.
- A heard-as spelling differs from its term by more than letter case (case is already fixed by the term).
- Pack files contain no recorded speech, transcripts or personal names. Public organisations are allowed.
- Nothing from `local/` is tracked by git (`test/no-recorded-data.test.mjs`).
