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

// Everyday English words. A heard-as made only of these would rewrite ordinary speech
// ("case on" -> caisson in "just in case on Friday"), unless it is only the term re-spaced.
const COMMON = new Set(`a about above across after again against all almost alone along already also always am among an and
another any anyone anything are area around as ask at away back bad be because become been before began behind being
below best better between big both but by call came can case cause change check city close come could cut day did
different do does done down during each early east end even ever every eye face fact far feel few find fine first five
follow for form four free from full gave get give go going gold golf good got great group had hand hard has have he head
hear help her here high him his hold home hot hour house how however i if important in into is it its just keep kind
know land large last late later lead left less let life light like line little live long look made make man many may me
mean men might mind more most move much must my name near need never new next night no not now number of off often old
on once one only open or order other our out over own part people place plan play point power put real right road room
run said same saw say school sea see seem set she should show side since small so some something sound start state still
stop such sure take talk tell than that the their them then there these they thing think this those though three through
time to today together too top took toward try turn two under until up upon us use very wait walk want was watch water
way we well went were what when where which while white who whole why will with without word work world would write year
yes yet you young your mega over hand note bill mark fair cell pipe lay mat well head sub board case cut code base`.split(/\s+/));

const letters = (s) => s.toLowerCase().replace(/[^\p{L}\p{N}]/gu, '');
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
      for (const h of e.heard) {
        const key = h.toLowerCase();
        if (key === e.term.toLowerCase()) problems.push(`${e.term}: heard-as equals the term`);
        else if (owner.has(key) && owner.get(key) !== e.term) problems.push(`${e.term}: heard-as "${h}" already belongs to ${owner.get(key)}`);
        owner.set(key, e.term);
        const [a, b] = [letters(h), letters(e.term)];
        if (a + 's' === b || b + 's' === a || a + 'es' === b || b + 'es' === a) problems.push(`${e.term}: "${h}" is only a plural or singular form`);
        if (a !== b && words(h).every((w) => COMMON.has(w))) problems.push(`${e.term}: "${h}" is made only of everyday English words`);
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
