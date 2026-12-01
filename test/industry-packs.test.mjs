// Industry packs (engine-rs/engine/packs/*.csv) are vocabulary the speech model is primed with and
// the heard-as fixes applied to live captions. A bad entry rewrites correct speech, so every pack
// is checked here against the invariants in docs/specs/industry-packs.model.md.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { parseCsv, GLOSSARY_MAX } from '../src/lib/glossary.js';

const DIR = 'engine-rs/engine/packs';
const REGISTRY = 'engine-rs/engine/src/packs.rs';
const MIN_TERMS = 60;
// Codes a per-language translation may use (`id:...|th:...`). Keep in step with the engine's LANG_NAMES.
const LANGS = new Set(['en', 'id', 'ms', 'th', 'vi', 'tl', 'my', 'km', 'lo', 'ta', 'zh', 'ja', 'ko', 'pt', 'tet', 'hi', 'ar', 'de', 'fr', 'es', 'ru', 'it', 'nl', 'pl', 'tr', 'uk']);

// Everyday English words. A heard-as made only of these would rewrite ordinary speech ("case on" ->
// caisson in "just in case on Friday", "pay now" -> PayNow). A re-spaced lower-case compound is the
// one exception ("top sides" -> topsides): the fix only joins words. A term made only of everyday
// words in Title Case ("Public Bank") would re-case normal speech, since a term also matches itself. Not checked: spelled-out letters ("A I A") and forms with a hyphen or digit, which normal
// speech does not produce.
const COMMON = new Set(readFileSync('test/fixtures/common-english-words.txt', 'utf8')
  .split(/\r?\n/).filter((l) => !l.startsWith('#')).join(' ').split(/\s+/).filter(Boolean));

const letters = (s) => s.toLowerCase().replace(/[^\p{L}\p{N}]/gu, '');
const everyday = (s) => {
  const w = words(s);
  return !/[-\d]/.test(s) && !w.every((x) => x.length === 1) && w.every((x) => COMMON.has(x));
};
const words = (s) => s.toLowerCase().split(/[^\p{L}\p{N}']+/u).filter(Boolean);

function packs() {
  return readdirSync(DIR).filter((f) => f.endsWith('.csv')).sort();
}

test('the packs folder holds the EPCI pack and only well-named CSV files', () => {
  const files = packs();
  assert.ok(files.includes('epci-offshore.csv'));
  for (const f of files) assert.match(f, /^[a-z0-9]+(-[a-z0-9]+)*\.csv$/, f);
});

for (const file of packs()) {
  test(`pack ${file} keeps the pack invariants`, () => {
    const text = readFileSync(join(DIR, file), 'utf8');
    assert.equal(text.split(/\r?\n/)[0].trim(), 'term,heard_as,translation', 'header');
    const { entries, errors } = parseCsv(text);
    assert.deepEqual(errors, [], 'parse errors');
    const rows = text.split(/\r?\n/).slice(1).filter((l) => l.trim()).length;
    assert.equal(entries.length, rows, 'a term appears twice (parseCsv keeps only the last)');
    assert.ok(entries.length >= MIN_TERMS, `${entries.length} terms, at least ${MIN_TERMS} expected`);
    assert.ok(entries.length <= GLOSSARY_MAX);

    const owner = new Map(); // heard or term (lower case) -> term
    for (const e of entries) owner.set(e.term.toLowerCase(), e.term);
    const problems = [];
    for (const e of entries) {
      // All-capital acronyms are exempt: the engine leaves a case-only match of one alone (glossary.js).
      if (e.term !== e.term.toLowerCase() && e.term !== e.term.toUpperCase() && everyday(e.term)) {
        problems.push(`${e.term}: the term is everyday English in another letter case`);
      }
      for (const h of e.heard) {
        const key = h.toLowerCase();
        if (key === e.term.toLowerCase()) problems.push(`${e.term}: heard-as equals the term`);
        else if (owner.has(key) && owner.get(key) !== e.term) problems.push(`${e.term}: heard-as "${h}" already belongs to ${owner.get(key)}`);
        owner.set(key, e.term);
        const [a, b] = [letters(h), letters(e.term)];
        if (a + 's' === b || b + 's' === a || a + 'es' === b || b + 'es' === a) problems.push(`${e.term}: "${h}" is only a plural or singular form`);
        const respaced = a === b && e.term === e.term.toLowerCase();
        if (!respaced && everyday(h)) problems.push(`${e.term}: "${h}" is made only of everyday English words`);
      }
      const tr = e.translation;
      if (tr && tr.includes(':')) {
        for (const part of tr.split('|')) {
          const m = /^([a-z]{2,3}):(.+)$/.exec(part.trim());
          if (!m) problems.push(`${e.term}: translation part "${part}" is not lang:text`);
          else if (!LANGS.has(m[1])) problems.push(`${e.term}: unknown translation language ${m[1]}`);
        }
      }
    }
    assert.deepEqual(problems, []);
  });
}

test('every pack is registered in the engine', { skip: !existsSync(REGISTRY) && 'engine pack registry not written yet' }, () => {
  const src = readFileSync(REGISTRY, 'utf8');
  for (const f of packs()) assert.ok(src.includes(`packs/${f}`), `${f} is not in ${REGISTRY}`);
});
