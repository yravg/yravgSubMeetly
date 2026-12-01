// Only demo media may be in the repository. Audio, video and caption files recorded or downloaded
// on a computer (meetings, test sets from public talks) stay in local/, which is never tracked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';

const MEDIA = /\.(mp3|m4a|webm|ogg|flac|opus|mp4|mkv|mov|srt|vtt|wav|aiff)$/i;
// Demo media: CC0 samples, synthetic test voices, add-on sounds.
const DEMO = [/^test\/samples\/cc0\//, /^island\/crates\/poni-core\/tests\/fixtures\//, /^island\/addons\//];

function tracked() {
  try {
    return execFileSync('git', ['ls-files', '-z'], { encoding: 'utf8' }).split('\0').filter(Boolean);
  } catch {
    return null; // not a git checkout (release copy): nothing to check
  }
}

test('no recorded media outside the demo folders is tracked', (t) => {
  const files = tracked();
  if (!files) return t.skip('not a git checkout');
  const bad = files.filter((f) => MEDIA.test(f) && !DEMO.some((d) => d.test(f)));
  assert.deepEqual(bad, [], 'move these to local/ (never committed)');
});

test('nothing under local/ or recordings/ is tracked', (t) => {
  const files = tracked();
  if (!files) return t.skip('not a git checkout');
  assert.deepEqual(files.filter((f) => /^(local|recordings)\//.test(f)), []);
});
