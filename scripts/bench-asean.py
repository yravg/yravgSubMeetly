#!/usr/bin/env python3
"""
Local ASEAN speech, translation, code-switching (A09), and context (A16) benchmark (A20).

Results are written only under local/bench-asean/ (gitignored, per engine revision).
Zero third-party Python dependencies required for MT, code-switching, context, and local WAV ASR.
Optional: set HF_TOKEN to fetch openlanguagedata/flores_plus devtest (including tet_Latn).
"""

from __future__ import annotations

import argparse
from collections import Counter
from datetime import datetime, timezone
import json
import math
import os
from pathlib import Path
import re
import statistics
import struct
import subprocess
import sys
import time
import unicodedata
import urllib.error
import urllib.parse
import urllib.request
import wave

REPO_ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = REPO_ROOT / "local" / "bench-asean"

# FLORES+ config codes for ASEAN languages (verified in docs/research/asean-models.md).
FLORES_CONFIGS = {
    "en": "eng_Latn",
    "id": "ind_Latn",
    "ms": "zsm_Latn",
    "th": "tha_Thai",
    "vi": "vie_Latn",
    "tl": "tgl_Latn",
    "my": "mya_Mymr",
    "km": "khm_Khmr",
    "lo": "lao_Laoo",
    "ta": "tam_Taml",
    "zh": "zho_Hans",
    "pt": "por_Latn",
    "tet": "tet_Latn",
}

# FLEURS config codes for ASEAN speech recognition (no tet in FLEURS).
FLEURS_CONFIGS = {
    "id": "id_id",
    "ms": "ms_my",
    "th": "th_th",
    "vi": "vi_vn",
    "tl": "fil_ph",
    "my": "my_mm",
    "km": "km_kh",
    "lo": "lo_la",
    "ta": "ta_in",
    "zh": "cmn_hans_cn",
    "en": "en_us",
    "pt": "pt_br",
}

CER_LANGS = {"th", "km", "lo", "my", "zh"}

# Unicode script ranges matching engine-rs/engine/src/translate.rs::char_matches_script.
SCRIPT_RANGES = {
    "th": [(0x0E00, 0x0E7F)],
    "km": [(0x1780, 0x17FF), (0x19E0, 0x19FF)],
    "lo": [(0x0E80, 0x0EFF)],
    "my": [(0x1000, 0x109F), (0xA9E0, 0xA9FF), (0xAA60, 0xAA7F)],
    "ta": [(0x0B80, 0x0BFF)],
    "zh": [(0x3400, 0x4DBF), (0x4E00, 0x9FFF), (0xF900, 0xFAFF)],
}

# Built-in curated ASEAN business/meeting parallel benchmark (runs offline without HF_TOKEN).
# Each item: (src_lang, tgt_lang, source_text, reference_text)
BUILTIN_MT_PAIRS = [
    ("en", "id", "Please confirm the updated project schedule before Friday afternoon.", "Mohon konfirmasi jadwal proyek yang diperbarui sebelum Jumat sore."),
    ("en", "id", "We need to complete the safety inspection before starting commissioning.", "Kita perlu menyelesaikan inspeksi keselamatan sebelum memulai komisioning."),
    ("en", "ms", "Please share the revised budget report with the finance committee today.", "Sila kongsikan laporan belanjawan yang disemak dengan jawatankuasa kewangan hari ini."),
    ("en", "ms", "The supplier confirmed that all spare parts will arrive next Tuesday.", "Pembekal mengesahkan bahawa semua alat ganti akan tiba Selasa depan."),
    ("en", "th", "Please review the meeting minutes and send your comments by tomorrow.", "กรุณาตรวจสอบรายงานการประชุมและส่งความคิดเห็นภายในวันพรุ่งนี้"),
    ("en", "th", "The operations team will test the backup generator this weekend.", "ทีมปฏิบัติการจะทดสอบเครื่องกำเนิดไฟฟ้าสำรองสุดสัปดาห์นี้"),
    ("en", "vi", "Please confirm the delivery date with our logistics partner in Ho Chi Minh City.", "Vui lòng xác nhận ngày giao hàng với đối tác logistics của chúng tôi tại Thành phố Hồ Chí Minh."),
    ("en", "vi", "We will hold a technical review after the system upgrade is complete.", "Chúng tôi sẽ tổ chức buổi đánh giá kỹ thuật sau khi nâng cấp hệ thống hoàn tất."),
    ("en", "tl", "Please submit the quarterly compliance report before the end of the month.", "Pakisumite ang quarterly compliance report bago matapos ang buwan."),
    ("en", "tl", "The engineering team will inspect the substation tomorrow morning.", "Susuriin ng engineering team ang substation bukas ng umaga."),
    ("en", "my", "Please send the updated contract draft to the legal team today.", "ကျေးဇူးပြု၍ ပြင်ဆင်ထားသော စာချုပ်မူကြမ်းကို ဥပဒေအဖွဲ့ထံ ယနေ့ ပေးပို့ပါ။"),
    ("en", "km", "Please confirm the meeting time with all regional managers.", "សូមបញ្ជាក់ម៉ោងប្រជុំជាមួយអ្នកគ្រប់គ្រងតំបន់ទាំងអស់។"),
    ("en", "lo", "Please prepare the monthly sales summary before Monday morning.", "ກະລຸນາກະກຽມສະຫຼຸບຍອດຂາຍປະຈຳເດືອນກ່ອນຕອນເຊົ້າວັນຈັນ."),
    ("en", "ta", "Please share the final approval document with the project director.", "தயவுசெய்து இறுதி ஒப்புதல் ஆவணத்தை திட்ட இயக்குநருடன் பகிரவும்."),
    ("en", "tet", "Please confirm the meeting schedule for next week.", "Favór konfirma oráriu reuniaun ba semana oin."),
    ("en", "zh", "Please confirm the equipment delivery schedule before next Monday.", "请在下周一前确认设备交付时间表。"),
    ("id", "en", "Rapat evaluasi mingguan akan dimulai pukul sembilan pagi waktu Jakarta.", "The weekly evaluation meeting will start at nine in the morning Jakarta time."),
    ("ms", "en", "Semua dokumen tender mesti dihantar sebelum jam lima petang.", "All tender documents must be submitted before five in the afternoon."),
    ("th", "en", "ทีมวิศวกรกำลังตรวจสอบระบบไฟฟ้าสำรองที่โรงงาน", "The engineering team is inspecting the backup power system at the plant."),
    ("vi", "en", "Chúng tôi cần phê duyệt ngân sách trước khi ký hợp đồng.", "We need budget approval before signing the contract."),
    ("tl", "en", "Kailangan nating tapusin ang pagsusuri bago magsimula ang operasyon.", "We need to finish the inspection before operations begin."),
    ("id", "ms", "Tim kami akan meninjau kontrak pemasok minggu depan.", "Pasukan kami akan menyemak kontrak pembekal minggu depan."),
]

# A09 code-switching evaluation set: Latin-script technical/industry jargon that must survive
# in Latin script inside ASEAN-language translations.
CODESWITCH_CASES = [
    {
        "id": "cs-id-epci",
        "src": "en",
        "tgt": "id",
        "field": "epci-offshore",
        "text": "Hold the SIMOPS meeting and close all HAZOP actions before issuing the PTW.",
        "keep_terms": ["SIMOPS", "HAZOP", "PTW"],
    },
    {
        "id": "cs-th-epci",
        "src": "en",
        "tgt": "th",
        "field": "epci-offshore",
        "text": "The contractor must complete LOTO verification before the FEED handover.",
        "keep_terms": ["LOTO", "FEED"],
    },
    {
        "id": "cs-ms-fintech",
        "src": "en",
        "tgt": "ms",
        "field": "fintech-payments",
        "text": "Ensure DuitNow settlement and KYC checks pass our API latency SLA.",
        "keep_terms": ["DuitNow", "KYC", "API", "SLA"],
    },
    {
        "id": "cs-id-fintech",
        "src": "en",
        "tgt": "id",
        "field": "fintech-payments",
        "text": "Merchant onboarding for QRIS must finish KYC verification within the SLA.",
        "keep_terms": ["QRIS", "KYC", "SLA"],
    },
    {
        "id": "cs-th-fintech",
        "src": "en",
        "tgt": "th",
        "field": "fintech-payments",
        "text": "Verify the PromptPay webhook API timeout before releasing the patch.",
        "keep_terms": ["PromptPay", "API"],
    },
    {
        "id": "cs-tl-logistics",
        "src": "en",
        "tgt": "tl",
        "field": "logistics",
        "text": "Confirm the Incoterms and BoL number with the customs broker before ETA.",
        "keep_terms": ["Incoterms", "ETA"],
    },
    {
        "id": "cs-vi-power",
        "src": "en",
        "tgt": "vi",
        "field": "power-grid",
        "text": "Submit the PPA tariff model and SCADA test report to EVN this Friday.",
        # EVN has an official Vietnamese pack translation ("Tập đoàn Điện lực Việt Nam");
        # PPA and SCADA must remain verbatim in Latin script.
        "keep_terms": ["PPA", "SCADA"],
    },
    {
        "id": "cs-id-power",
        "src": "en",
        "tgt": "id",
        "field": "power-grid",
        "text": "PLN requested the updated BESS capacity curve before COD sign-off.",
        "keep_terms": ["PLN", "BESS", "COD"],
    },
]

# A16 context-aware translation pairs: line 2 has pronouns/ellipses resolved by line 1.
CONTEXT_CASES = [
    {
        "id": "ctx-id-valve",
        "src": "en",
        "tgt": "id",
        "field": "epci-offshore",
        "prev": "The offshore gas compressor tripped during startup because of a faulty pressure valve.",
        "text": "We will replace it tonight and re-test it at dawn.",
    },
    {
        "id": "ctx-th-substation",
        "src": "en",
        "tgt": "th",
        "field": "power-grid",
        "prev": "The 115 kV substation transformer showed high dissolved gas readings.",
        "text": "Please isolate it before the maintenance crew arrives.",
    },
    {
        "id": "ctx-ms-policy",
        "src": "en",
        "tgt": "ms",
        "field": "banking",
        "prev": "Bank Negara Malaysia kept the overnight policy rate unchanged this quarter.",
        "text": "They will review it again after the inflation figures come out.",
    },
    {
        "id": "ctx-vi-shipment",
        "src": "en",
        "tgt": "vi",
        "field": "logistics",
        "prev": "The reefer container from Haiphong was delayed at customs clearance.",
        "text": "Make sure it stays below minus eighteen degrees until release.",
    },
    {
        "id": "ctx-tl-audit",
        "src": "en",
        "tgt": "tl",
        "field": "banking",
        "prev": "The external auditor flagged three unreconciled treasury entries.",
        "text": "Please resolve them before the board meeting on Thursday.",
    },
]


def _normalize_text(text: str) -> str:
    text = unicodedata.normalize("NFKC", text or "").lower().strip()
    # Keep letters, numbers, and whitespace; drop punctuation.
    chars = [c if (unicodedata.category(c)[0] in ("L", "N") or c.isspace()) else " " for c in text]
    return re.sub(r"\s+", " ", "".join(chars)).strip()


def _edit_distance(ref_seq: list[str], hyp_seq: list[str]) -> int:
    n, m = len(ref_seq), len(hyp_seq)
    if n == 0:
        return m
    if m == 0:
        return n
    prev = list(range(m + 1))
    curr = [0] * (m + 1)
    for i in range(1, n + 1):
        curr[0] = i
        r = ref_seq[i - 1]
        for j in range(1, m + 1):
            cost = 0 if r == hyp_seq[j - 1] else 1
            curr[j] = min(prev[j] + 1, curr[j - 1] + 1, prev[j - 1] + cost)
        prev, curr = curr, prev
    return prev[m]


def wer(ref: str, hyp: str) -> float:
    r = _normalize_text(ref).split()
    h = _normalize_text(hyp).split()
    if not r:
        return 0.0 if not h else 1.0
    return _edit_distance(r, h) / len(r)


def cer(ref: str, hyp: str) -> float:
    r = list(_normalize_text(ref).replace(" ", ""))
    h = list(_normalize_text(hyp).replace(" ", ""))
    if not r:
        return 0.0 if not h else 1.0
    return _edit_distance(r, h) / len(r)


def _ngrams(seq: list[str] | str, n: int) -> Counter:
    if len(seq) < n:
        return Counter()
    if isinstance(seq, str):
        return Counter(seq[i : i + n] for i in range(len(seq) - n + 1))
    return Counter(tuple(seq[i : i + n]) for i in range(len(seq) - n + 1))


def chrf_pp(ref: str, hyp: str, char_order: int = 6, word_order: int = 2, beta: float = 2.0) -> float:
    """Compute chrF++ score in [0.0, 100.0] (Popovic 2017)."""
    ref_c = "".join((ref or "").split())
    hyp_c = "".join((hyp or "").split())
    ref_w = _normalize_text(ref).split()
    hyp_w = _normalize_text(hyp).split()

    prec_sum = 0.0
    rec_sum = 0.0
    orders = 0

    for n in range(1, char_order + 1):
        r_ng = _ngrams(ref_c, n)
        h_ng = _ngrams(hyp_c, n)
        r_tot = sum(r_ng.values())
        h_tot = sum(h_ng.values())
        if r_tot == 0 and h_tot == 0:
            continue
        overlap = sum((r_ng & h_ng).values())
        prec_sum += (overlap / h_tot) if h_tot else 0.0
        rec_sum += (overlap / r_tot) if r_tot else 0.0
        orders += 1

    for n in range(1, word_order + 1):
        r_ng = _ngrams(ref_w, n)
        h_ng = _ngrams(hyp_w, n)
        r_tot = sum(r_ng.values())
        h_tot = sum(h_ng.values())
        if r_tot == 0 and h_tot == 0:
            continue
        overlap = sum((r_ng & h_ng).values())
        prec_sum += (overlap / h_tot) if h_tot else 0.0
        rec_sum += (overlap / r_tot) if r_tot else 0.0
        orders += 1

    if orders == 0:
        return 100.0 if ref_c == hyp_c else 0.0
    avg_p = prec_sum / orders
    avg_r = rec_sum / orders
    beta2 = beta * beta
    denom = beta2 * avg_p + avg_r
    if denom == 0.0:
        return 0.0
    return 100.0 * (1.0 + beta2) * avg_p * avg_r / denom


def script_match_ratio(text: str, lang: str) -> float:
    """Fraction of alphabetic chars matching the expected script for non-Latin targets."""
    ranges = SCRIPT_RANGES.get(lang)
    if not ranges:
        return 1.0
    total = 0
    matched = 0
    for ch in text or "":
        if not ch.isalpha():
            continue
        total += 1
        cp = ord(ch)
        if any(lo <= cp <= hi for lo, hi in ranges):
            matched += 1
    return (matched / total) if total else 0.0


def code_switch_score(hyp: str, expected_terms: list[str]) -> tuple[int, int, list[str]]:
    """Return (kept_count, total_count, missing_terms) checking Latin jargon survival."""
    missing = []
    for term in expected_terms:
        if term not in (hyp or ""):
            missing.append(term)
    return len(expected_terms) - len(missing), len(expected_terms), missing


def git_rev() -> str:
    try:
        return subprocess.check_output(
            ["git", "rev-parse", "--short", "HEAD"], cwd=str(REPO_ROOT), text=True
        ).strip()
    except Exception:
        return "unknown"


def http_json(url: str, body: bytes | None = None, content_type: str = "text/plain; charset=utf-8", timeout: float = 60.0) -> tuple[dict, float]:
    req = urllib.request.Request(
        url,
        data=body,
        method="POST" if body is not None else "GET",
        headers={"Content-Type": content_type} if body is not None else {},
    )
    t0 = time.perf_counter()
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        raw = resp.read().decode("utf-8", errors="replace")
    elapsed_ms = (time.perf_counter() - t0) * 1000.0
    return json.loads(raw), elapsed_ms


def fetch_flores_plus(langs: list[str], limit: int, token: str) -> dict[str, list[str]]:
    """Fetch aligned FLORES+ devtest sentences via Hugging Face datasets-server API."""
    out: dict[str, list[str]] = {}
    for code in langs:
        cfg = FLORES_CONFIGS.get(code)
        if not cfg:
            continue
        q = urllib.parse.urlencode(
            {
                "dataset": "openlanguagedata/flores_plus",
                "config": cfg,
                "split": "devtest",
                "offset": 0,
                "limit": limit,
            }
        )
        url = f"https://datasets-server.huggingface.co/rows?{q}"
        req = urllib.request.Request(
            url, headers={"Authorization": f"Bearer {token}", "User-Agent": "kasi-bench-asean"}
        )
        with urllib.request.urlopen(req, timeout=30) as resp:
            data = json.loads(resp.read().decode("utf-8"))
        out[code] = [row["row"]["text"] for row in data.get("rows", [])]
    return out


def load_mt_pairs(source: str, limit: int, langs_filter: set[str] | None) -> list[tuple[str, str, str, str]]:
    if source == "flores":
        token = os.environ.get("HF_TOKEN", "").strip()
        if not token:
            raise RuntimeError("HF_TOKEN is required for --source flores (openlanguagedata/flores_plus is gated=auto)")
        target_langs = sorted(langs_filter or set(FLORES_CONFIGS.keys()))
        need = sorted(set(target_langs) | {"en"})
        rows = fetch_flores_plus(need, limit, token)
        pairs: list[tuple[str, str, str, str]] = []
        en_rows = rows.get("en", [])
        for code in target_langs:
            if code == "en":
                continue
            tgt_rows = rows.get(code, [])
            for src_t, ref_t in zip(en_rows, tgt_rows):
                pairs.append(("en", code, src_t, ref_t))
        return pairs

    pairs = list(BUILTIN_MT_PAIRS)
    if langs_filter:
        pairs = [p for p in pairs if p[0] in langs_filter or p[1] in langs_filter]
    return pairs[:limit] if limit > 0 else pairs


def run_mt(base_url: str, pairs: list[tuple[str, str, str, str]], fast: bool) -> dict:
    results = []
    by_pair: dict[str, list[dict]] = {}
    for src, tgt, text, ref in pairs:
        params = {"src": src, "tgt": tgt}
        if fast:
            params["fast"] = "1"
        url = f"{base_url}/translate?{urllib.parse.urlencode(params)}"
        payload, elapsed_ms = http_json(url, text.encode("utf-8"))
        hyp = (payload.get("text") or "").strip()
        score = chrf_pp(ref, hyp)
        s_ratio = script_match_ratio(hyp, tgt)
        rec = {
            "pair": f"{src}->{tgt}",
            "src": src,
            "tgt": tgt,
            "source": text,
            "ref": ref,
            "hyp": hyp,
            "chrf_pp": round(score, 2),
            "script_ratio": round(s_ratio, 3),
            "ms": round(elapsed_ms, 1),
            "engine_ms": payload.get("ms"),
            "via": payload.get("translate_via"),
            "model": payload.get("translate_model"),
        }
        results.append(rec)
        by_pair.setdefault(rec["pair"], []).append(rec)

    summary = {}
    for pair, items in sorted(by_pair.items()):
        scores = [x["chrf_pp"] for x in items]
        lat = [x["ms"] for x in items]
        sr = [x["script_ratio"] for x in items]
        summary[pair] = {
            "n": len(items),
            "chrf_pp_mean": round(statistics.mean(scores), 2),
            "script_ratio_min": round(min(sr), 3),
            "ms_p50": round(statistics.median(lat), 1),
        }

    all_scores = [x["chrf_pp"] for x in results]
    all_ms = [x["ms"] for x in results]
    return {
        "n": len(results),
        "fast": fast,
        "chrf_pp_mean": round(statistics.mean(all_scores), 2) if all_scores else 0.0,
        "ms_p50": round(statistics.median(all_ms), 1) if all_ms else 0.0,
        "ms_p95": round(sorted(all_ms)[min(len(all_ms) - 1, math.floor(0.95 * len(all_ms)))], 1) if all_ms else 0.0,
        "by_pair": summary,
        "items": results,
    }


def run_codeswitch(base_url: str, fast: bool) -> dict:
    items = []
    kept_plain_total = 0
    kept_pack_total = 0
    terms_total = 0
    for case in CODESWITCH_CASES:
        base_params = {"src": case["src"], "tgt": case["tgt"]}
        if fast:
            base_params["fast"] = "1"
        p_plain, ms_plain = http_json(
            f"{base_url}/translate?{urllib.parse.urlencode(base_params)}",
            case["text"].encode("utf-8"),
        )
        hyp_plain = (p_plain.get("text") or "").strip()
        k_plain, tot, miss_plain = code_switch_score(hyp_plain, case["keep_terms"])

        pack_params = dict(base_params, field=case["field"])
        p_pack, ms_pack = http_json(
            f"{base_url}/translate?{urllib.parse.urlencode(pack_params)}",
            case["text"].encode("utf-8"),
        )
        hyp_pack = (p_pack.get("text") or "").strip()
        k_pack, _, miss_pack = code_switch_score(hyp_pack, case["keep_terms"])

        kept_plain_total += k_plain
        kept_pack_total += k_pack
        terms_total += tot
        items.append(
            {
                "id": case["id"],
                "pair": f"{case['src']}->{case['tgt']}",
                "field": case["field"],
                "terms": case["keep_terms"],
                "plain_hyp": hyp_plain,
                "plain_kept": k_plain,
                "plain_missing": miss_plain,
                "plain_ms": round(ms_plain, 1),
                "pack_hyp": hyp_pack,
                "pack_kept": k_pack,
                "pack_missing": miss_pack,
                "pack_ms": round(ms_pack, 1),
            }
        )
    return {
        "n": len(items),
        "terms_total": terms_total,
        "plain_retention_pct": round(100.0 * kept_plain_total / terms_total, 1) if terms_total else 100.0,
        "pack_retention_pct": round(100.0 * kept_pack_total / terms_total, 1) if terms_total else 100.0,
        "items": items,
    }


def run_context(base_url: str, fast: bool) -> dict:
    """Measure A16: translation with vs without prev line (quality & latency delta)."""
    items = []
    plain_lat = []
    ctx_lat = []
    for case in CONTEXT_CASES:
        base_params = {"src": case["src"], "tgt": case["tgt"], "field": case["field"]}
        if fast:
            base_params["fast"] = "1"
        p_plain, ms_plain = http_json(
            f"{base_url}/translate?{urllib.parse.urlencode(base_params)}",
            case["text"].encode("utf-8"),
        )
        ctx_params = dict(base_params, prev=case["prev"])
        p_ctx, ms_ctx = http_json(
            f"{base_url}/translate?{urllib.parse.urlencode(ctx_params)}",
            case["text"].encode("utf-8"),
        )
        plain_lat.append(ms_plain)
        ctx_lat.append(ms_ctx)
        items.append(
            {
                "id": case["id"],
                "pair": f"{case['src']}->{case['tgt']}",
                "prev": case["prev"],
                "text": case["text"],
                "plain_hyp": (p_plain.get("text") or "").strip(),
                "ctx_hyp": (p_ctx.get("text") or "").strip(),
                "plain_ms": round(ms_plain, 1),
                "ctx_ms": round(ms_ctx, 1),
            }
        )
    p50_plain = statistics.median(plain_lat) if plain_lat else 0.0
    p50_ctx = statistics.median(ctx_lat) if ctx_lat else 0.0
    delta_pct = ((p50_ctx - p50_plain) / p50_plain * 100.0) if p50_plain > 0 else 0.0
    return {
        "n": len(items),
        "plain_ms_p50": round(p50_plain, 1),
        "ctx_ms_p50": round(p50_ctx, 1),
        "latency_delta_pct": round(delta_pct, 1),
        "within_10pct_gate": delta_pct <= 10.0,
        "items": items,
    }


def _wav_to_pcm_f32le(wav_path: Path) -> bytes:
    with wave.open(str(wav_path), "rb") as w:
        if w.getframerate() != 16000 or w.getnchannels() != 1 or w.getsampwidth() != 2:
            raise ValueError(f"{wav_path}: expected 16 kHz mono 16-bit PCM WAV")
        raw = w.readframes(w.getnframes())
    n = len(raw) // 2
    samples = struct.unpack(f"<{n}h", raw)
    return struct.pack(f"<{n}f", *(s / 32768.0 for s in samples))


def run_asr(base_url: str, fleurs_dir: Path, langs_filter: set[str] | None) -> dict:
    """Run ASR benchmark on local WAV+manifest fixtures under fleurs_dir/<lang>/manifest.jsonl."""
    if not fleurs_dir.exists():
        return {"skipped": True, "reason": f"{fleurs_dir} does not exist"}
    by_lang = {}
    all_items = []
    for lang_dir in sorted(p for p in fleurs_dir.iterdir() if p.is_dir()):
        lang = lang_dir.name
        if langs_filter and lang not in langs_filter:
            continue
        manifest = lang_dir / "manifest.jsonl"
        if not manifest.exists():
            continue
        lang_items = []
        for line in manifest.read_text(encoding="utf-8").splitlines():
            if not line.strip():
                continue
            entry = json.loads(line)
            wav_path = lang_dir / entry["audio"]
            pcm = _wav_to_pcm_f32le(wav_path)
            params = urllib.parse.urlencode({"src": lang, "tgt": "none", "language": lang})
            payload, elapsed_ms = http_json(
                f"{base_url}/draft?{params}",
                pcm,
                content_type="application/octet-stream",
            )
            hyp = (payload.get("source") or "").strip()
            ref = entry["text"]
            metric_name = "cer" if lang in CER_LANGS else "wer"
            err = cer(ref, hyp) if metric_name == "cer" else wer(ref, hyp)
            rec = {
                "lang": lang,
                "audio": entry["audio"],
                "ref": ref,
                "hyp": hyp,
                "metric": metric_name,
                "error_rate": round(err, 4),
                "ms": round(elapsed_ms, 1),
                "asr_ms": payload.get("asr_ms"),
            }
            lang_items.append(rec)
            all_items.append(rec)
        if lang_items:
            by_lang[lang] = {
                "n": len(lang_items),
                "metric": lang_items[0]["metric"],
                "mean_error_pct": round(100.0 * statistics.mean(x["error_rate"] for x in lang_items), 2),
                "ms_p50": round(statistics.median(x["ms"] for x in lang_items), 1),
            }
    return {"n": len(all_items), "by_lang": by_lang, "items": all_items}


def format_markdown(report: dict) -> str:
    lines = [
        f"# ASEAN Benchmark Report ({report['rev']}, {report['timestamp']})",
        "",
        f"- Engine URL: `{report['engine_url']}`",
        f"- ASR model: `{report['health'].get('model')}` ({report['health'].get('device')})",
        f"- Translation model: `{report['health'].get('translate_model')}`",
        "",
    ]
    if "mt" in report:
        mt = report["mt"]
        lines.extend(
            [
                "## Translation (MT — chrF++)",
                "",
                f"- Samples: {mt['n']} | Mean chrF++: **{mt['chrf_pp_mean']}** | Latency p50: **{mt['ms_p50']} ms** | p95: **{mt['ms_p95']} ms**",
                "",
                "| Pair | N | chrF++ | Min script ratio | p50 ms |",
                "| --- | ---: | ---: | ---: | ---: |",
            ]
        )
        for pair, s in mt["by_pair"].items():
            lines.append(
                f"| {pair} | {s['n']} | {s['chrf_pp_mean']} | {s['script_ratio_min']} | {s['ms_p50']} |"
            )
        lines.append("")
    if "codeswitch" in report:
        cs = report["codeswitch"]
        lines.extend(
            [
                "## Code-Switching Jargon Preservation (A09)",
                "",
                f"- Terms tested: {cs['terms_total']} across {cs['n']} cases",
                f"- Plain retention: **{cs['plain_retention_pct']}%** | With pack field: **{cs['pack_retention_pct']}%**",
                "",
            ]
        )
    if "context" in report:
        ctx = report["context"]
        gate = "PASS" if ctx["within_10pct_gate"] else "FAIL"
        lines.extend(
            [
                "## Context-Aware Translation Latency & Delta (A16)",
                "",
                f"- Plain p50: **{ctx['plain_ms_p50']} ms** | With `prev` p50: **{ctx['ctx_ms_p50']} ms** | Delta: **{ctx['latency_delta_pct']:+.1f}%** ({gate} <= +10%)",
                "",
            ]
        )
    if "asr" in report and not report["asr"].get("skipped"):
        asr = report["asr"]
        lines.extend(["## Speech Recognition (ASR — WER/CER)", "", "| Lang | N | Metric | Mean % | p50 ms |", "| --- | ---: | --- | ---: | ---: |"])
        for lang, s in asr["by_lang"].items():
            lines.append(f"| {lang} | {s['n']} | {s['metric'].upper()} | {s['mean_error_pct']}% | {s['ms_p50']} |")
        lines.append("")
    return "\n".join(lines)


def self_test() -> None:
    assert wer("hello world", "hello world") == 0.0
    assert abs(wer("hello world", "hello there") - 0.5) < 1e-6
    assert cer("สวัสดี", "สวัสดี") == 0.0
    assert chrf_pp("Please confirm the schedule", "Please confirm the schedule") > 99.9
    assert chrf_pp("กรุณาตรวจสอบรายงานการประชุม", "กรุณาตรวจสอบรายงาน") > 40.0
    assert script_match_ratio("กรุณาตรวจสอบ", "th") == 1.0
    assert script_match_ratio("Hello world", "th") == 0.0
    kept, tot, miss = code_switch_score("Mohon tutup tindakan HAZOP sebelum PTW.", ["HAZOP", "PTW"])
    assert (kept, tot, miss) == (2, 2, [])
    print("bench-asean self-test OK")


def main() -> int:
    ap = argparse.ArgumentParser(description="ASEAN speech/MT/code-switch/context benchmark (A20)")
    ap.add_argument("--url", default="http://127.0.0.1:17865", help="Engine base URL")
    ap.add_argument("--mode", choices=["mt", "codeswitch", "context", "asr", "all"], default="all")
    ap.add_argument("--source", choices=["builtin", "flores"], default="builtin")
    ap.add_argument("--limit", type=int, default=0, help="Max MT items (0 = all builtin, or 30 for flores)")
    ap.add_argument("--langs", default="", help="Comma-separated language codes filter")
    ap.add_argument("--fast", action="store_true", default=True, help="Use fast=1 live caption mode (default)")
    ap.add_argument("--accurate", action="store_true", help="Disable fast=1 mode")
    ap.add_argument("--fleurs-dir", default=str(REPO_ROOT / "local" / "fleurs"), help="Local FLEURS WAV directory")
    ap.add_argument("--label", default="", help="Optional run label suffix")
    ap.add_argument("--self-test", action="store_true", help="Run metric unit checks and exit")
    args = ap.parse_args()

    if args.self_test:
        self_test()
        return 0

    fast = not args.accurate
    langs_filter = {x.strip() for x in args.langs.split(",") if x.strip()} or None
    base_url = args.url.rstrip("/")

    health, _ = http_json(f"{base_url}/health")
    rev = git_rev()
    ts = datetime.now(timezone.utc).strftime("%Y%m%d-%H%M%S")
    report: dict = {
        "rev": rev,
        "timestamp": ts,
        "label": args.label,
        "engine_url": base_url,
        "health": {
            "model": health.get("model"),
            "translate_model": health.get("translate_model"),
            "device": health.get("device"),
            "gpu": health.get("gpu"),
        },
    }

    if args.mode in ("mt", "all"):
        limit = args.limit or (30 if args.source == "flores" else 0)
        pairs = load_mt_pairs(args.source, limit, langs_filter)
        report["mt"] = run_mt(base_url, pairs, fast=fast)
    if args.mode in ("codeswitch", "all"):
        report["codeswitch"] = run_codeswitch(base_url, fast=fast)
    if args.mode in ("context", "all"):
        report["context"] = run_context(base_url, fast=fast)
    if args.mode in ("asr", "all"):
        report["asr"] = run_asr(base_url, Path(args.fleurs_dir), langs_filter)

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    suffix = f"-{args.label}" if args.label else ""
    stem = f"{rev}-{ts}{suffix}"
    json_path = OUT_DIR / f"{stem}.json"
    md_path = OUT_DIR / f"{stem}.md"
    json_path.write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")
    md_text = format_markdown(report)
    md_path.write_text(md_text, encoding="utf-8")
    print(md_text)
    print(f"Saved: {json_path}")
    print(f"Saved: {md_path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
