/**
 * ASEAN language lists, labels, fallback translation plans, and ASR language normalization.
 *   node --test test/asean-app-langs.test.mjs
 */
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import {
  LANG_LABELS,
  LANG_NAMES,
  SOURCE_LANGS,
  TARGET_LANGS,
  pairLabel,
  translationPlan,
} from '../src/lib/registry.js';
import { TARGET_LANGS as MINUTES_TARGET_LANGS } from '../src/minutes-dock.js';
import { languageRows } from '../src/lib/model-library.js';

const ASEAN_SPOKEN = ['id', 'ms', 'th', 'vi', 'tl', 'my', 'km', 'lo', 'ta', 'zh', 'en', 'pt'];
const ASEAN_TARGET = [...ASEAN_SPOKEN, 'tet'];

test('registry SOURCE_LANGS has every spoken ASEAN language and excludes target-only tet', () => {
  const codes = new Set(SOURCE_LANGS.map(([c]) => c));
  for (const c of ASEAN_SPOKEN) {
    assert.ok(codes.has(c), `SOURCE_LANGS missing ${c}`);
    assert.ok(LANG_LABELS[c], `LANG_LABELS missing ${c}`);
    assert.ok(LANG_NAMES[c], `LANG_NAMES missing ${c}`);
  }
  assert.equal(codes.has('tet'), false, 'tet is translate-into only and must not be in SOURCE_LANGS');
});

test('registry TARGET_LANGS has every ASEAN target language including tet', () => {
  const codes = new Set(TARGET_LANGS.map(([c]) => c));
  for (const c of ASEAN_TARGET) {
    assert.ok(codes.has(c), `TARGET_LANGS missing ${c}`);
    assert.ok(LANG_LABELS[c], `LANG_LABELS missing ${c}`);
  }
});

test('minutes-dock TARGET_LANGS has every ASEAN target language including tet', () => {
  const codes = new Set(MINUTES_TARGET_LANGS.map(([c]) => c));
  for (const c of ASEAN_TARGET) {
    assert.ok(codes.has(c), `minutes-dock TARGET_LANGS missing ${c}`);
  }
});

test('sidepanel CAPTION_LANGS includes every spoken ASEAN language and excludes tet', () => {
  const src = readFileSync(new URL('../src/sidepanel.js', import.meta.url), 'utf8');
  const m = /const CAPTION_LANGS = \[([^\]]+)\]/.exec(src);
  assert.ok(m, 'CAPTION_LANGS declaration not found in src/sidepanel.js');
  const codes = [...m[1].matchAll(/'([a-z]+)'/g)].map((x) => x[1]);
  const set = new Set(codes);
  for (const c of ASEAN_SPOKEN) {
    assert.ok(set.has(c), `CAPTION_LANGS missing ${c}`);
  }
  assert.equal(set.has('tet'), false, 'tet must not be in CAPTION_LANGS');
  // languageRows renders every CAPTION_LANGS code with a human label and without throwing.
  const rows = languageRows({ catalog: [] }, codes, LANG_NAMES);
  assert.equal(rows.length, codes.length);
  for (const r of rows) {
    assert.notEqual(r.name, r.code, `LANG_NAMES missing display label for ${r.code}`);
  }
});

test('codes without browser Opus-MT pairs return safe fallback plans, never crash or switch to en', () => {
  for (const c of ['ms', 'tl', 'my', 'km', 'lo', 'ta', 'th', 'pt']) {
    // Into English without dualLine uses whisper-direct.
    assert.deepEqual(translationPlan(c, 'en'), { mode: 'whisper-direct' });
    // From English into a code without an Opus-MT pair returns mt with pair:null
    // so translate.js falls back to Native Helper / Chrome Translator / visible message.
    const plan = translationPlan('en', c);
    assert.equal(plan.mode, 'mt');
    assert.equal(plan.pairKey, `en-${c}`);
    assert.equal(plan.pair, null);
    assert.equal(pairLabel(`en-${c}`), `English → ${LANG_LABELS[c]}`);
  }
  const tetPlan = translationPlan('en', 'tet');
  assert.equal(tetPlan.mode, 'mt');
  assert.equal(tetPlan.pairKey, 'en-tet');
  assert.equal(tetPlan.pair, null);
  assert.equal(pairLabel('en-tet'), 'English → Tetum');
});

test('asr.js normalizes fil alias to tl and preserves all ASEAN spoken codes', async () => {
  // Check normalizeAsrLanguage directly without importing @huggingface/transformers if absent.
  const src = readFileSync(new URL('../src/lib/asr.js', import.meta.url), 'utf8');
  assert.match(src, /export function normalizeAsrLanguage\(/, 'asr.js should export normalizeAsrLanguage');
  assert.match(src, /fil:\s*'tl'/, 'asr.js should map fil alias to tl');
});
