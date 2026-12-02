import { test } from 'node:test';
import assert from 'node:assert/strict';
import { packAddHeard, teachPackCorrection } from '../src/lib/notes-api.js';

test('teachPackCorrection reads active field from /ui-prefs and posts to /packs/heard', async () => {
  const calls = [];
  const fakeFetch = async (url, init = {}) => {
    calls.push({ url, method: init.method || 'GET', body: init.body ? JSON.parse(init.body) : null });
    if (url.endsWith('/ui-prefs')) {
      return { ok: true, status: 200, json: async () => ({ field: 'epci-oil-gas' }) };
    }
    if (url.endsWith('/packs/heard')) {
      return { ok: true, status: 200, json: async () => ({ ok: true, field: 'epci-oil-gas', term: 'SIMOPS', heard: 'sim ops', ownerTerms: 1 }) };
    }
    throw new Error(`unexpected url ${url}`);
  };

  const res = await teachPackCorrection('http://127.0.0.1:17865', { from: 'sim ops', to: 'SIMOPS' }, { fetchImpl: fakeFetch });
  assert.equal(res.ok, true);
  assert.equal(calls.length, 2);
  assert.equal(calls[0].url, 'http://127.0.0.1:17865/ui-prefs');
  assert.equal(calls[1].url, 'http://127.0.0.1:17865/packs/heard');
  assert.deepEqual(calls[1].body, { field: 'epci-oil-gas', term: 'SIMOPS', heard: 'sim ops' });
});

test('teachPackCorrection falls back to general and never throws when helper is offline or rejects', async () => {
  const calls = [];
  const rejectingFetch = async (url, init = {}) => {
    calls.push({ url, body: init.body ? JSON.parse(init.body) : null });
    if (url.endsWith('/ui-prefs')) throw new Error('ECONNREFUSED');
    return { ok: false, status: 400, json: async () => ({ error: 'everyday word' }) };
  };

  const res = await teachPackCorrection('http://127.0.0.1:17865', { from: 'pee el en', to: 'PLN' }, { fetchImpl: rejectingFetch });
  assert.equal(res.ok, false);
  assert.equal(res.error, 'everyday word');
  assert.equal(calls[1].body.field, 'general');

  // Same-case or empty corrections are skipped without network traffic.
  const skipped = await teachPackCorrection('http://127.0.0.1:17865', { from: 'simops', to: 'SIMOPS' }, { fetchImpl: rejectingFetch });
  assert.equal(skipped.skipped, true);
});

test('packAddHeard throws with status on non-2xx', async () => {
  const fakeFetch = async () => ({ ok: false, status: 400, json: async () => ({ error: 'bad heard form' }) });
  await assert.rejects(
    () => packAddHeard('http://127.0.0.1:17865', { field: 'general', term: 'PLN', heard: 'pln' }, fakeFetch),
    (err) => err.status === 400 && /bad heard form/.test(err.message),
  );
});
