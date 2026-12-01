#!/usr/bin/env node
// Generates engine-rs/engine/tests/data/glossary-golden.json from src/lib/glossary.js
// so the Rust port in engine-rs/engine/src/glossary.rs can assert identical output.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';
import { applyGlossary } from '../src/lib/glossary.js';

const OUT = 'engine-rs/engine/tests/data/glossary-golden.json';

const EPCI = [
  { term: 'SIMOPS', heard: ['sim ops', 'seam ops'], translation: '' },
  { term: 'J-tube', heard: ['jay tube', 'j tube'], translation: '' },
  { term: 'PTTEP', heard: ['p t t e p', 'ปตทสผ'], translation: '' },
  { term: 'wellhead', heard: ['well head'], translation: 'id:kepala sumur|th:หัวหลุม|vi:đầu giếng|ms:kepala telaga' },
  { term: 'flare', heard: ['flair'], translation: 'suar' },
  { term: 'RFSU', heard: ['r f s u'], translation: '' },
  { term: 'HUC', heard: ['hook up and commissioning', 'h u c'], translation: '' },
];

const OVERLAP = [
  { term: 'AB', heard: ['a b'], translation: '' },
  { term: 'A B C', heard: ['a b c'], translation: '' },
  { term: 'C++', heard: ['see plus plus', 'c++'], translation: '' },
  { term: 'C', heard: ['see'], translation: '' },
];

const SCRIPTS = [
  { term: 'Kubernetes', heard: ['库伯尼特斯', 'クーバネティス'], translation: '' },
  { term: 'PTTEP', heard: ['ปตทสผ'], translation: '' },
  { term: 'LaoTech', heard: ['ລາວເທັກ'], translation: '' },
  { term: 'KhmerCode', heard: ['ខ្មែរកូដ'], translation: '' },
  { term: 'MyanmarCode', heard: ['မြန်မာကုဒ်'], translation: '' },
];

const CASES = [
  // Empty and no-op cases (1-5)
  { name: 'empty_text', text: '', entries: EPCI, mode: 'source', lang: '' },
  { name: 'empty_entries', text: 'Check sim ops now', entries: [], mode: 'source', lang: '' },
  { name: 'no_match', text: 'The schedule looks fine for Friday.', entries: EPCI, mode: 'source', lang: '' },
  { name: 'already_exact_unmarked', text: 'SIMOPS and PTTEP signed off on J-tube.', entries: EPCI, mode: 'source', lang: '' },
  { name: 'whitespace_only', text: '   \t\n  ', entries: EPCI, mode: 'source', lang: '' },

  // Basic heard-as & case fixes (6-13)
  { name: 'basic_heard_as', text: 'We have sim ops tomorrow.', entries: EPCI, mode: 'source', lang: '' },
  { name: 'mixed_case_heard_as', text: 'Start Sim Ops and Jay Tube inspection.', entries: EPCI, mode: 'source', lang: '' },
  { name: 'all_caps_heard_as', text: 'CALL P T T E P ABOUT R F S U.', entries: EPCI, mode: 'source', lang: '' },
  { name: 'case_fix_on_term_itself', text: 'simops and pttep are ready', entries: EPCI, mode: 'source', lang: '' },
  { name: 'mixed_exact_and_wrong_case', text: 'PTTEP met pttep and p t t e p', entries: EPCI, mode: 'source', lang: '' },
  { name: 'multiple_occurrences_marks_at', text: 'sim ops then seam ops then SIMOPS then sim ops', entries: EPCI, mode: 'source', lang: '' },
  { name: 'hyphenated_term', text: 'Inspect j-tube and jay tube at deck.', entries: EPCI, mode: 'source', lang: '' },
  { name: 'punctuation_around_term', text: '(sim ops), "jay tube" — r f s u!', entries: EPCI, mode: 'source', lang: '' },

  // Word boundaries (14-18)
  { name: 'word_boundary_prefix_blocked', text: 'xsim ops and supersimops stay untouched', entries: EPCI, mode: 'source', lang: '' },
  { name: 'word_boundary_suffix_blocked', text: 'sim opsx and wellhead1 stay untouched', entries: EPCI, mode: 'source', lang: '' },
  { name: 'word_boundary_underscore_blocked', text: 'my_simops and sim_ops_2 stay untouched', entries: EPCI, mode: 'source', lang: '' },
  { name: 'word_boundary_start_and_end', text: 'sim ops', entries: EPCI, mode: 'source', lang: '' },
  { name: 'word_boundary_digits_block', text: '2sim ops3 and 1pttep2', entries: EPCI, mode: 'source', lang: '' },

  // Overlaps & regex metacharacters & no re-scan (19-25)
  { name: 'longest_first_overlap', text: 'say a b c then a b', entries: OVERLAP, mode: 'source', lang: '' },
  { name: 'regex_metachars_cpp', text: 'use c++ and see plus plus now', entries: OVERLAP, mode: 'source', lang: '' },
  { name: 'no_rescan_replacement', text: 'A B C stays A B C', entries: [{ term: 'X', heard: ['A B C'], translation: '' }, { term: 'Y', heard: ['X'], translation: '' }], mode: 'source', lang: '' },
  { name: 'chain_no_rescan', text: 'foo and bar', entries: [{ term: 'bar', heard: ['foo'], translation: '' }, { term: 'baz', heard: ['bar'], translation: '' }], mode: 'source', lang: '' },
  { name: 'first_entry_wins_same_variant', text: 'check alpha', entries: [{ term: 'First', heard: ['alpha'], translation: '' }, { term: 'Second', heard: ['alpha'], translation: '' }], mode: 'source', lang: '' },
  { name: 'special_chars_in_term', text: 'cost is $100 (net) [ok]', entries: [{ term: 'USD 100', heard: ['$100 (net)'], translation: '' }], mode: 'source', lang: '' },
  { name: 'dot_and_star_literal', text: 'match a.b not axb', entries: [{ term: 'A-B', heard: ['a.b'], translation: '' }], mode: 'source', lang: '' },

  // CJK & ASEAN non-spaced scripts (26-32)
  { name: 'cjk_han_no_boundary', text: '我们用库伯尼特斯部署服务', entries: SCRIPTS, mode: 'source', lang: '' },
  { name: 'cjk_katakana_no_boundary', text: '今日はクーバネティスを使います', entries: SCRIPTS, mode: 'source', lang: '' },
  { name: 'thai_no_boundary', text: 'เราประชุมกับปตทสผวันนี้', entries: SCRIPTS, mode: 'source', lang: '' },
  { name: 'lao_no_boundary', text: 'ພວກເຮົາໃຊ້ລາວເທັກມື້ນີ້', entries: SCRIPTS, mode: 'source', lang: '' },
  { name: 'khmer_no_boundary', text: 'យើងប្រើខ្មែរកូដថ្ងៃនេះ', entries: SCRIPTS, mode: 'source', lang: '' },
  { name: 'myanmar_no_boundary', text: 'ကျွန်တော်တို့မြန်မာကုဒ်သုံးတယ်', entries: SCRIPTS, mode: 'source', lang: '' },
  { name: 'thai_mixed_with_latin', text: 'ทีมปตทสผตรวจ sim ops และ jay tube', entries: EPCI, mode: 'source', lang: '' },

  // Translation mode: per-language & plain & fallback (33-42)
  { name: 'tr_per_lang_id', text: 'Periksa wellhead dan flare sekarang.', entries: EPCI, mode: 'translation', lang: 'id' },
  { name: 'tr_per_lang_th', text: 'ตรวจสอบ wellhead และ well head วันนี้', entries: EPCI, mode: 'translation', lang: 'th' },
  { name: 'tr_per_lang_vi', text: 'Kiểm tra wellhead hôm nay.', entries: EPCI, mode: 'translation', lang: 'vi' },
  { name: 'tr_per_lang_ms', text: 'Semak wellhead dan flare.', entries: EPCI, mode: 'translation', lang: 'ms' },
  { name: 'tr_per_lang_region_tag', text: 'Periksa wellhead baru.', entries: EPCI, mode: 'translation', lang: 'id-ID' },
  { name: 'tr_per_lang_missing_falls_back_to_term', text: 'Check well head and Wellhead.', entries: EPCI, mode: 'translation', lang: 'ja' },
  { name: 'tr_per_lang_empty_lang_falls_back', text: 'Check well head.', entries: EPCI, mode: 'translation', lang: '' },
  { name: 'tr_plain_cell_any_lang', text: 'Check flare and flair.', entries: EPCI, mode: 'translation', lang: 'fr' },
  { name: 'tr_empty_cell_keeps_term', text: 'Periksa sim ops dan pttep.', entries: EPCI, mode: 'translation', lang: 'id' },
  { name: 'tr_colon_not_lang_map_stays_plain', text: 'Check note.', entries: [{ term: 'note', heard: [], translation: 'Ratio: 1:2' }], mode: 'translation', lang: 'id' },
  { name: 'source_mode_ignores_translation_cell', text: 'Install wellhead and flare.', entries: EPCI, mode: 'source', lang: 'id' },
  { name: 'tr_3letter_lang_tet', text: 'Haree wellhead agora.', entries: [{ term: 'wellhead', heard: [], translation: 'tet:ulun posu|id:kepala sumur' }], mode: 'translation', lang: 'tet' },

  // E2b: all-caps acronyms skip case-only fixes (45-50)
  { name: 'acronym_who_lower_skipped', text: 'who is speaking today', entries: [{ term: 'WHO', heard: ['w h o'], translation: '' }], mode: 'source', lang: '' },
  { name: 'acronym_who_title_skipped', text: 'Who called the meeting', entries: [{ term: 'WHO', heard: ['w h o'], translation: '' }], mode: 'source', lang: '' },
  { name: 'acronym_who_exact_unmarked', text: 'WHO published the guidance', entries: [{ term: 'WHO', heard: ['w h o'], translation: '' }], mode: 'source', lang: '' },
  { name: 'acronym_mas_indonesian_skipped', text: 'Mas Andi dan mas Budi hadir di rapat MAS', entries: [{ term: 'MAS', heard: ['m a s'], translation: '' }], mode: 'source', lang: '' },
  { name: 'acronym_pln_heard_as_still_fixed', text: 'Hubungi P L N segera', entries: [{ term: 'PLN', heard: ['P L N'], translation: '' }], mode: 'source', lang: '' },
  { name: 'lowercase_term_topsides_still_fixes_title', text: 'Inspect Topsides before sailaway', entries: [{ term: 'topsides', heard: [], translation: '' }], mode: 'source', lang: '' },
];

const golden = CASES.map((c) => ({
  ...c,
  expected: applyGlossary(c.text, c.entries, c.mode, c.lang),
}));

mkdirSync(dirname(OUT), { recursive: true });
writeFileSync(OUT, `${JSON.stringify(golden, null, 2)}\n`, 'utf8');
console.log(`Wrote ${golden.length} golden cases to ${OUT}`);
