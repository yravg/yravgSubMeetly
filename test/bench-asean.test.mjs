import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';

const PY = process.platform === 'win32' ? 'python' : 'python3';
const SCRIPT = resolve('scripts/bench-asean.py');

function runPy(code) {
  return execFileSync(PY, ['-c', code], {
    encoding: 'utf8',
    env: { ...process.env, PYTHONUTF8: '1' },
  }).trim();
}

test('bench-asean.py passes built-in metric self-test', () => {
  const out = execFileSync(PY, [SCRIPT, '--self-test'], {
    encoding: 'utf8',
    env: { ...process.env, PYTHONUTF8: '1' },
  }).trim();
  assert.match(out, /self-test OK/);
});

test('bench-asean.py covers all 11 ASEAN country languages in FLORES_CONFIGS and BUILTIN_MT_PAIRS', () => {
  const json = runPy(`
import importlib.util, json
spec = importlib.util.spec_from_file_location("b", r"${SCRIPT}")
m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
targets = sorted({p[1] for p in m.BUILTIN_MT_PAIRS})
print(json.dumps({"flores": sorted(m.FLORES_CONFIGS.keys()), "targets": targets, "cs": len(m.CODESWITCH_CASES), "ctx": len(m.CONTEXT_CASES)}))
`);
  const data = JSON.parse(json);
  for (const code of ['id', 'ms', 'th', 'vi', 'tl', 'my', 'km', 'lo', 'ta', 'tet', 'zh', 'en']) {
    assert.ok(data.flores.includes(code), `FLORES_CONFIGS missing ${code}`);
    assert.ok(data.targets.includes(code), `BUILTIN_MT_PAIRS missing target ${code}`);
  }
  assert.ok(data.cs >= 8, 'code-switching set should cover multiple ASEAN languages');
  assert.ok(data.ctx >= 5, 'context set should cover multiple ASEAN languages');
});

test('bench-asean.py chrF++, WER, CER and code-switch retention behave on ASEAN scripts', () => {
  const json = runPy(`
import importlib.util, json
spec = importlib.util.spec_from_file_location("b", r"${SCRIPT}")
m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
print(json.dumps({
    "wer_zero": m.wer("Rapat dimulai jam 9.", "rapat dimulai jam 9"),
    "cer_th": m.cer("สวัสดีครับ", "สวัสดี"),
    "chrf_exact": m.chrf_pp("សូមបញ្ជាក់ម៉ោងប្រជុំ", "សូមបញ្ជាក់ម៉ោងប្រជុំ"),
    "chrf_diff": m.chrf_pp("สวัสดีครับ", "Hello world"),
    "script_km": m.script_match_ratio("សូមបញ្ជាក់", "km"),
    "script_my": m.script_match_ratio("ကျေးဇူးပြု၍", "my"),
    "cs": list(m.code_switch_score("Pastikan QRIS dan KYC selesai sesuai SLA", ["QRIS", "KYC", "SLA"])),
}))
`);
  const d = JSON.parse(json);
  assert.equal(d.wer_zero, 0);
  assert.ok(d.cer_th > 0 && d.cer_th < 0.6);
  assert.ok(d.chrf_exact > 99.9);
  assert.ok(d.chrf_diff < 5.0);
  assert.equal(d.script_km, 1.0);
  assert.equal(d.script_my, 1.0);
  assert.deepEqual(d.cs, [3, 3, []]);
});
