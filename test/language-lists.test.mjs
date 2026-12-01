// Seven places list the caption languages (engine, pill, app window, extension). A code the engine does
// not know is silently turned into Auto-detect (spoken) or English (target), so every picker's codes
// must be in the engine's LANG_NAMES, and every ASEAN language must be offered everywhere.
// docs/roadmap/asean-languages.md, A01 and A02.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { SOURCE_LANGS, TARGET_LANGS } from '../src/lib/registry.js';

const ASEAN_SPOKEN = ['en', 'id', 'ms', 'th', 'vi', 'tl', 'my', 'km', 'lo', 'ta', 'zh', 'pt'];
const ASEAN_TARGET = [...ASEAN_SPOKEN, 'tet'];

// The quoted codes inside the bracket list that follows `decl` in `file`.
function codes(file, decl, quote = '"') {
  const src = readFileSync(file, 'utf8');
  const at = src.indexOf(decl);
  assert.ok(at >= 0, `${decl} not found in ${file}`);
  const open = src.indexOf('= [', at);
  const close = src.indexOf('];', open);
  const body = src.slice(open, close);
  const re = quote === '"' ? /\(?"([a-z]{2,4})"/g : /\['([a-z]{2,4})'/g;
  return [...body.matchAll(re)].map((m) => m[1]);
}
const lineCodes = (file, decl) => {
  const line = readFileSync(file, 'utf8').split('\n').find((l) => l.includes(decl));
  assert.ok(line, `${decl} not found in ${file}`);
  return [...line.matchAll(/'([a-z]{2,4})'/g)].map((m) => m[1]);
};

const engine = new Set(codes('engine-rs/engine/src/translate.rs', 'const LANG_NAMES'));
const lists = {
  'engine TARGET_LANGS': { codes: codes('engine-rs/engine/src/app.rs', 'const TARGET_LANGS'), target: true },
  'pill LANGS (spoken)': { codes: codes('island/crates/poni-core/src/capture.rs', 'pub const LANGS'), target: false },
  'pill Translate into': {
    codes: [...codes('island/crates/poni-core/src/capture.rs', 'pub const LANGS'), ...codes('island/crates/poni-core/src/capture.rs', 'pub const TARGET_ONLY_LANGS')],
    target: true,
  },
  'app SOURCE_LANGS': { codes: SOURCE_LANGS.map(([c]) => c).filter((c) => c !== 'auto'), target: false },
  'app TARGET_LANGS': { codes: TARGET_LANGS.map(([c]) => c), target: true },
  'Minutes dock TARGET_LANGS': { codes: codes('src/minutes-dock.js', 'export const TARGET_LANGS', "'"), target: true },
  'Models tab CAPTION_LANGS': { codes: lineCodes('src/sidepanel.js', 'const CAPTION_LANGS'), target: false },
};

test('the engine knows every code a picker offers (no silent fallback)', () => {
  for (const [name, { codes: list }] of Object.entries(lists)) {
    assert.deepEqual(list.filter((c) => !engine.has(c)), [], `${name} has codes the engine does not know`);
  }
});

test('every ASEAN language is offered in every list', () => {
  for (const [name, { codes: list, target }] of Object.entries(lists)) {
    const want = target ? ASEAN_TARGET : ASEAN_SPOKEN;
    assert.deepEqual(want.filter((c) => !list.includes(c)), [], `${name} misses ASEAN languages`);
  }
});

test('Tetum is offered only as a translation target', () => {
  for (const [name, { codes: list, target }] of Object.entries(lists)) {
    if (!target) assert.ok(!list.includes('tet'), `${name} offers Tetum as a spoken language`);
  }
});

test('the Models tab filter lists the pill caption languages', () => {
  assert.deepEqual([...lists['Models tab CAPTION_LANGS'].codes].sort(), [...lists['pill LANGS (spoken)'].codes].sort());
});
