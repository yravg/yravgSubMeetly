# Serah terima proyek

## Identitas dan koordinasi

- Diperbarui: 2026-09-05, Asia/Shanghai.
- Plan: `908756ef-363c-43d5-8a2b-bb7f2037295b` — UI Interaktif & Rilis Menyeluruh.
- Workspace: `08b7acf5-2182-429d-a223-5b94ea703f8b`.
- Repo binding: `f8186cc1-132d-4316-8853-600a60adf935`, provider `local`.
- Binding repo yang ada dipertahankan; jangan `connect` ulang atau pindah workspace.

## Posisi sekarang

**Plan NgodingPakeAI selesai** (semua task `done`), **gate rilis CLEAR**, dan final `sync`
sudah dijalankan (234 ringkasan, wiki dibangun ulang).

**Peringatan yang masih berlaku:** `dist/` pernah menjadi satu-satunya tempat fitur dock
hidup. Sumbernya kini ada di `src/` (lihat butir 27), jadi `npm run build` aman. Kalau kelak
menemukan fitur yang hanya ada di `dist/`, jangan build sebelum sumbernya dipulihkan —
build menyalin `src/` menimpa `dist/`.

## Selesai di sesi ini

### Fase 4 — backend (7 task)
1. `run.sh` tidak lagi bergantung pada `.venv/bin/activate` (venv dibuat di path lama).
2. Pemilihan runtime CPU/GPU: `GET`/`POST /engine/device` (klien sudah memanggilnya sejak lama,
   server tak pernah mengimplementasikannya). `test/native-device.test.mjs` 9/9.
3. Status Native Messaging: aksi `ping` + `nativeHostConnection()`; diagnostik kini membedakan
   `forbidden`/`crashed`/`not-installed`. `test/native-connection.test.mjs` 9/9.
4. Transkripsi streaming berkas besar (RAM O(jendela)). `test/native-streaming.test.mjs` 9/9.
5. Helper dibatasi ke loopback — sebelumnya `Access-Control-Allow-Origin: *`.
   `test/native-origin.test.mjs` 7/7.
6. Normalisasi ekspor SRT/VTT/TXT — **VTT tanpa baris kosong sesudah header membuat ffmpeg
   membuang cue pertama, dan dengan `NOTE` membuang seluruhnya** (Chrome memaafkannya).
   Juga: stempel waktu `NaN`, cue tak urut. Dua berkas `test/*.test.js` ternyata tidak pernah
   dijalankan — glob `npm test` kini mencakupnya.
7. Dokumentasi instalasi Win/Linux + `native/run.bat`; ditemukan `run.sh` mengekspor model
   **MLX khusus Apple di semua OS** sehingga faster-whisper tidak bisa memuatnya.
8. QA lintas-OS: `npm run smoke:crossos` (9 pemeriksaan, diuji negatif) + `scripts/e2e-crossos.mjs`.
9. Benchmark >2 GiB: pada berkas 2,5 GiB nyata — 51 jendela, 4,23 jam audio, 12,4 dtk,
   **puncak RSS 108 MB vs 110 MB untuk berkas 17× lebih kecil**. Unggah HTTP 2.684.455.278 byte persis.

### Fase 5 — frontend (5 task)
10. **Materi Chrome Web Store.** Screenshot kini ditangkap dari `app.html` (panel produksi),
    bukan harness lama; skripnya menegaskan lebar, gagal bila ada galat halaman, dan membuang
    tangkapan usang. `store/listing.md` + `SUBMIT.md` diperbarui.
11. **Panduan pengguna ekstensi Chrome** — `docs/USER-GUIDE.md`.
12. **Panduan pengguna macOS** — `docs/USER-GUIDE-MACOS.md`.
    Keduanya dibaca `test/guide.html` (satu sumber, dirender `test/mini-markdown.js`) dan
    tertaut dari menu `app.html`. Rute `/docs` dan `/native` ditambahkan ke lab-server.
13. **Layout Side Panel transkripsi** — diverifikasi lengkap (5 kartu) dan dijaga tes.
14. **Penerima segmen & status transkrip** — diverifikasi: interim → final, tag arah dua arah,
    status pipeline dan galat. Kontrak bidangnya `source`/`translation`, **bukan** `src`/`tgt`.

### Fase 5 — 9 task terakhir (sesi lanjutan, pengguna pergi 2 jam)
Semua ditutup dengan verifikasi perilaku di `app.html`, dijaga `test/app-surfaces.test.mjs` (12 tes):
15. **Overlay subtitel di-host `app.html`** — `test/app.html` memuat `dist/content.js`; mock meneruskan
    `{target:'content'}` dan `chrome.tabs.sendMessage`. Catatan kontrak: final dari offscreen **tanpa**
    bidang `interim`; `interim:false` = sinyal hapus draf (demo `overlay-test.html` lama salah, diperbaiki).
16. **`window.__labMock`** di `chrome-mock.js`: `helper.mode` passthrough/offline/fixture, `latencyMs`,
    `failNext`, log permintaan — membuka pengujian helper mati / fixture tanpa jaringan.
17. Pemilihan Native Helper, status mesin (fixture), indikator cadangan (helper mati → peringatan model),
    prioritas perangkat CPU/CUDA + mode manual (MLX → tombol dikunci).
18. Halaman berkas (unggah → staging chunked OPFS), status & Batalkan (`offline-cancel` terkirim),
    hasil + ekspor TXT/SRT/VTT lewat normalizer (VTT punya baris kosong; SRT diawali cue metadata 1 ms —
    desain lama yang disengaja).
19. **Gate rilis dibuka.** E2E realtime gagal karena `scripts/e2e*.mjs` default ke Google Chrome bermerek,
    yang sejak Chrome 137 mengabaikan `--load-extension` → SW tak pernah muncul → timeout 20 dtk.
    Kini default Chrome for Testing (override `PUPPETEER_EXECUTABLE_PATH`). `npm run e2e` PASS (subtitel
    setelah 90 dtk, overlay terinjeksi). `npm run release:gate` → **CLEAR**.
20. `PROJECT-CONTEXT.md` dibuat; `guide.html` menampilkan ketiga panduan (`?doc=`), termasuk
    `USER-GUIDE-WINLINUX.md`; perender kini mendukung kutipan `>`.

### Permintaan langsung pengguna (di luar plan NgodingPakeAI) — sesi ini
21. **Tipe proyek pada notulen** — `projectType` di `createMeeting` (14 nilai, `PROJECT_TYPES` di
    `notes-schema.js`), pemilih di kartu rekam (`#notes-project-type`), preferensi terakhir
    (`notesProjectType`), diwariskan `startNextMeeting`, tampil di ekspor MD/TXT, register punya
    filter `#pt-filter` + optgroup di `#m-switch` + badge `#m-ptype`.
22. **"End & draft" menghasilkan draf dari baris sesi** — dulu hanya berhenti & buka register; kini
    `draftFromSession` di `notes-panel.js` memakai `generateNotesFromTranscript` (jalur yang sama
    dengan tempel-Teams) dan menggabungkan bendera yang sudah ada.
23. **Pustaka 214 transkrip** (`src/lib/sample-library.js`, generator deterministik, 13 bidang,
    26 seri mingguan = 76%, indeks 29 KB) — diimpor per seri lewat pipeline asli. Tes 9/9.
24. **Training/gamify ala DCS_DocConSystem** — `learning-progress.js` (XP/level 7 tingkat/21
    achievement/pemahaman/rentetan, idempoten per kunci event), `learning-tours.js` (3 tur, target
    `data-tour`), `learning-quiz.js` (5 jenis pertanyaan). UI di `src/minutes-extras.js` (overlay
    Library + Training, tour spotlight), dipasang dari `minutes.js`; XP saat `acceptWithXp` dan
    `doIssue`. Tes: learning 19, `test/register-extras.test.mjs` (Puppeteer) 5.
    Catatan kontrak: `recordQuizAnswer(state, questionId, correct)` memberi XP sendiri —
    jangan dipanggil bersama `awardEvent`.

### Fase 5 — layer backend (23 task, sesi lanjutan)
Dibuka setelah pengguna mengubah status task Windows di web UI. Penutupan per task dan buktinya:

| Task | Bukti |
| --- | --- |
| Kebijakan privasi CWS | `store/PRIVACY.md` ditulis ulang sesuai kode (izin, storage, notulen, learning, retensi, formulir data-usage); `SUBMIT.md` langkah 3 |
| Paket MV3 CWS | `npm run pack:store` (31 MB, 35 berkas); `test/store-package.test.mjs` 4/4 (MV3, versi, tanpa junk, izin ↔ MV3-AUDIT) |
| Uji cepat 26 sub-fitur | `npm run smoke -- --crossos` 26/26 + 9/9 |
| Uji alur penuh lintas platform | `npm run e2e:crossos` 10/10 (ffmpeg membaca ulang ekspor) |
| Tolok ukur lab | `bench-lab.py` diperbaiki (dekode ffmpeg; MP3 CC0 tanpa bidang `text`) — lihat catatan |
| Panduan build / QA / checklist rilis | `docs/DEVELOPMENT.md`, `docs/QA.md`, `docs/RELEASE-CHECKLIST.md` |
| Deteksi ketersediaan mesin; state manager failover; konfigurasi prioritas | `test/engine-tier.test.mjs` 9/9 (engine-tier, device-tier, engine-session dengan fetch distub); settings via `chrome.storage.local` dibuktikan E2E (`e2e-native-engine`) |
| Tangkap audio tab; VAD + transkripsi lokal; kirim hasil & status ke UI; overlay | `npm run e2e` PASS (tabCapture → VAD → Whisper → `subtitle` → overlay terinjeksi); `test/app-surfaces.test.mjs` penerima segmen |
| Terjemahan lokal segmen | `test/translation-utils.test.mjs`, `src/lib/opus.js`, jalur Translator API; smoke MT |
| Native messaging audio/transkrip; protokol stream | `test/native-connection.test.mjs` 9/9 (framing 4-byte nyata), `native-protocol.js` |
| Native host terima chunk; pipeline transkripsi helper; progres & batal | `test/native-streaming.test.mjs` 9/9, `test/native-file-job.test.mjs`, job E2E crossos |
| Terjemahan lokal output di helper | `/translate`, `/draft`, `/translate_refine` (mlx-lm Qwen2.5) — dipakai bench-lab |
| Penyedia inferensi browser WebGPU | `src/lib/asr.js` pickDevice/hasWebGPU; `engine-tier` tes tier WebGPU; E2E berjalan WASM (WebGPU tak tersedia headless) |

**Residual yang jujur:** REL-03 (E2E `--native`) GAGAL hari ini: status "Listening" tercapai tapi `Waiting failed`
<2 menit (timeout 5 menit) — target kemungkinan ter-detach, bukan habis waktu; sisi server bersih
(POST `/transcribe` dengan Origin ekstensi → 200). Diulang dengan keluaran penuh setelah bench.

### Permintaan pengguna terakhir (2026-09-05 malam)
25. **Tab Performance** — `src/lib/perf-log.js` (sampel, p50/p95/RTF, impor bench, laporan), `src/lib/perf-charts.js`
    (SVG murni: bar ≤24px ujung membulat, scatter r=4 + cincin, garis 2px, grid hairline, teks token teks; palet
    `--viz-1..3` divalidasi `dataviz/validate_palette.js` untuk #1e1e1e dan terang), `src/perf-panel.js` (filter,
    KPI, chart/tabel, float/dock, ekspor/impor). Offscreen memancarkan `perf-sample` di 8 titik; background
    menyimpan `perfSamples` (≤3000) dan meneruskannya ke panel. Tes: `test/perf-log.test.mjs` 6, app-surfaces +2.
    Catatan kontrak bench: tahap `draft 0.35s` (spasi), platform dari `health.device`.
26. Kartu Native Helper collapsible (tertutup default, `uiCollapsed`); Install/Troubleshooting collapsible di
    `helper-guide.js` (`ui.open` kunci `sec:install`/`sec:ts`); `#helper-export` dipindah ke `#export-mount` di History
    oleh `mountHelperStatusCard`; default `srcLang` **zh** (sidepanel, interpreter, chrome-mock; tes export-browser
    mengharap `zh-en`).

### Animasi dok tampilan (2026-09-06, permintaan pengguna)
27. **Cincin tunggu menggantikan spinner.** Hover di tombol dok mini mengisi lingkaran SVG
    (`.viewdock-arm`, `stroke-dashoffset` 125,7 → 0) sampai penuh lalu dok membuka, jadi sisa
    waktunya terlihat. Durasi animasi dan timer memakai angka yang sama: JS memasang
    `--dock-arm-ms` di elemen dok, CSS membacanya.
28. **Buka/tutup dianimasikan dan berarah.** Menutup menyapu **kanan → kiri** menuju ikon,
    membuka **kiri → kanan**; sapuannya `clip-path` (bukan `scale`) supaya teks tidak gepeng.
    Setelah mengecil, outline hijau menelusuri keliling ikon sekali — dicerminkan
    (`rotate(-90deg) scaleX(-1)`) agar arah tempuhnya ikut kanan → kiri.
29. **Bisa diatur di panel Pengaturan (gigi kanan atas):** lama hover (Off/1s/**1,5s**/2s/3s,
    `dockArmMs`), gaya animasi (**Wipe**/Slide/Fade/Scale, `dockAnim` → atribut `data-anim`),
    dan kecepatan (Slow 1,6× / **Normal** / Fast 0,6× → `dockSpeed`, memasang `--dock-out-ms`
    dan `--dock-in-ms` yang juga dipakai `setTimeout`). Semua tersimpan di `ltsMinutesLayout`.
    `.settings-pop .seg2` kini membagi lebar rata (Density ikut rapi).
    Dijaga `test/dock-motion.test.mjs` (7 tes, Puppeteer di `dist/minutes.html`).
    Catatan: dok hidup di dalam `#workspace` yang **tersembunyi saat register kosong** —
    tes apa pun harus mengisi register dulu, kalau tidak `#dock-mini` berukuran 0×0.
30. **Panel Pengaturan terpotong di layar pendek.** Setelah tiga baris baru tingginya 803 px
    dengan `top: 38px` tetap, jadi di jendela lebih pendek dari ~860 px baris terakhir
    (kecepatan animasi, Reset layout) jatuh di luar layar dan **tidak bisa diklik sama sekali**.
    `.settings-pop` kini `max-height: calc(100vh - 58px)` + `overflow-y: auto`
    (`overscroll-behavior: contain`, scrollbar tipis). Dijaga tes pada tinggi 950/800/700/650:
    panel harus muat dan `#btn-layout-reset` harus lolos `elementFromPoint` setelah digulir.
31. **Meluber mendatar di bawah ~1070 px (lama, akhirnya diperbaiki).** Penyebabnya khusus appbar —
    isi halaman sendiri sudah muat; `scrollWidth` mentok 1070 karena deretan tombol toolbar tidak
    pernah menyusut. Akibatnya seluruh halaman menggulir mendatar dan popover yang ditambatkan
    `right: 0` (termasuk panel Pengaturan) jatuh di luar jendela. Pelipatan bertahap:
    ≤1100 px label tombol `.collapsible` (Add item, Export, Amend, Library, Training) dilipat jadi
    ikon; ≤880 px label pil On-device hilang dan `.mswitch` dibatasi 130 px; ≤720 px nama brand,
    label Issue MoM dan `#learn-pill` ikut disembunyikan. Dok dibatasi `max-width: calc(100vw - 16px)`
    dan **hanya `#tabs`** yang diberi `overflow-x` — bagian lain dok memuat popover yang akan
    terpotong kalau ikut jadi kontainer gulir.
    `paintStaticStrings()` kini juga menerapkan `data-t-title` (atribut itu sudah lama ada di markup
    tapi tidak pernah dipasang), supaya tombol yang tinggal ikon tetap punya tooltip yang diterjemahkan.
    Terukur bersih 1400 → 520 px; tes menjaga 1400/1100/1000/900/800/700/640.
32. **Wordmark dan jalan pulang di appbar (2026-09-07).** Ikon generik + teks "yraverageSubMin"
    diganti wordmark **yraverageSubMin**, memakai markup dan geometri yang sama dengan panel sisi
    (`.brand-word` + `.brand-pill`, lekuk kiri dari mask lingkaran) tapi dengan token minutes.css;
    di bawah 720 px hanya pilnya yang tersisa, dan mask dilepas supaya tetap terbaca sebagai kapsul.
    Remah **"Minutes" kini tautan ke halaman utama.** Perhatikan: `#crumbs` **ditimpa seluruhnya**
    tiap render rapat (dulu `$('#crumbs').innerHTML = …`), jadi tautannya akan hilang begitu ada
    rapat aktif — sekarang hanya `#crumb-trail` yang ditulis ulang dan `#crumb-home` bertahan.
    Media query ≤1100 px juga diubah: yang disembunyikan `#crumb-trail`, bukan `.crumbs`, supaya
    jalan pulang tetap ada di layar sempit. Tujuannya ditentukan saat boot — `/app.html` di lab,
    `sidepanel.html` saat `location.protocol === 'chrome-extension:'` karena **app.html tidak ikut
    dipaket** (`dist/` hanya berisi minutes/offscreen/sidepanel).
33. **Popover appbar tercetak di bawah halaman pada tema Coretax.** `html[data-theme="coretax"] .appbar`
    memakai `backdrop-filter`, dan itu **membuat stacking context**; `z-index: 60` pada `#settings-pop`
    dan `#export-menu` karena itu hanya berlaku *di dalam* appbar, yang sendirinya `position: static`
    tanpa z-index — seluruh popover jatuh ke belakang konten. Tema gelap lolos hanya karena
    `--glass-blur` di sana kosong, jadi bugnya tergantung tema. `.appbar` kini `position: relative;
    z-index: 55` — eksplisit di atas dok (45) dan toast (50), di bawah `.lt-overlay` (60) supaya
    overlay Library/Training tetap menutupi appbar. Tes menguji kedua tema untuk `#settings-pop`,
    `#export-menu`, dan urutan overlay; sudah diperiksa **gagal** kalau z-index-nya dilepas.

### Penyebab flaky `export-browser` akhirnya ketemu (2026-09-06)
Bukan beban mesin. Toast umpan balik (`.toast-stack`, fixed, bawah-tengah) memberi
`pointer-events: auto` pada **seluruh badan toast**, sehingga toast dari toggle pertama
menutupi checkbox opsi kedua: klik `bom` mendarat di `BUTTON.toast-close`. Diagnosis:
`elementFromPoint` pada titik klik saat waitForFunction habis waktu. Perbaikan di
`src/sidepanel.css` — badan toast `pointer-events: none`, hanya `.toast-close` yang `auto`.
Ini bug produk nyata: pengguna yang menyalakan dua opsi beruntun kehilangan klik kedua.
Setelah itu suite lulus 3/3 berturut-turut dalam ~2,5 dtk (dulu 5–32 dtk).

### Bug UI nyata yang ditemukan lewat app.html dan diperbaiki
- **Modal Pengaturan rusak total.** Satu `</div>` berlebih di `src/sidepanel.html` menutup
  `.modal-card` terlalu awal → `#settings-modal` punya 17 anak langsung; karena `.modal` adalah
  flex-row, 16 baris pengaturan berjajar dan meluber ke x = −701. Terjadi juga di ekstensi
  sungguhan, bukan hanya lab.
- **Tombol lebar app.html berhenti bekerja** setelah panel notulen me-render ulang:
  `transition: max-width` mengunci nilai lama meski `--shell-w` sudah berubah.
- **`export-browser.test.mjs` flaky** — kartu me-render ulang seluruh DOM saat checkbox diklik,
  klik kedua mendarat di simpul yang sudah dilepas.

Ketiganya dijaga `test/app-surfaces.test.mjs`.

### Pemulihan dock workspace Minutes (permintaan pengguna)
27. **Dock hanya ada di build lama.** `id="viewdock"` tidak pernah ter-commit di
    `src/minutes.html` (dibuktikan `git log -S` di semua cabang), `minutes.js` tak pernah
    memanggil `mountDock()`, CSS-nya nihil, dan `src/minutes-dock.js` menganggur tanpa pemakai.
    Dipulihkan dari build yang menyimpannya (esbuild menyalin apa adanya): HTML 164→320 baris,
    CSS 672→913 baris, 102 kunci i18n per bahasa, pemasangan `mountDock()`, dan `state.tgt`
    (popover terjemahan membacanya lalu melempar `undefined.toUpperCase`).
28. **Klik diam melepas dock dari tepinya.** Menekan tombol minimize memulai gestur `dockmove`;
    `endGesture` selalu menulis posisi baru, dan tanpa gerakan tidak ada snap-hint sehingga
    jatuh ke `'free'` di koordinat basi — dock mengambang di tengah konten. Kini posisi hanya
    berubah pada seretan nyata (ambang 6 px).
29. **`$('.main')` null di kerangka workspace** (kelas itu milik tata letak toolbar lama),
    membuat `paint()` melempar di tengah render dan membatalkan sisa halaman. Kini jatuh ke
    `#center`. Referensi panel dock juga dibuat lazy + tahan-null: lapisan tata letak tidak
    boleh sanggup menggagalkan render register.
30. **`scripts/lab-server.py`: `request_queue_size` 5 → 128.** Modul ES tanpa bundel membuat satu
    halaman meminta puluhan berkas serentak; koneksi di luar backlog di-reset
    (`ERR_CONNECTION_RESET`), satu modul gagal dimuat, dan halaman diam-diam kosong tanpa galat
    jelas. Ini juga menyembuhkan flakiness tes yang sudah lama ada.
31. **Baru:** hover 2 detik pada dock ter-minimize membukanya sendiri, dengan cincin penanda
    hitungan. Sentuh dilewati (tidak punya hover); meninggalkan tombol membatalkan.

## Verifikasi

- **Sync final NgodingPakeAI 2026-09-05** → `234 summarized, 235 sections, 34 unchanged` (run
  `aaeb8108-…`); siklus plan ditutup, wiki dibangun ulang otomatis. Tautan yang dicetak CLI:
  https://www.ngodingpakeai.com/workspace/08b7acf5-2182-429d-a223-5b94ea703f8b?plan=2f0a7eb0-348d-4904-9f14-77c68c89cb5f
- `npm test` → **306/306 lulus** (2026-09-16, kerangka Meetily Tahap 1; lihat catatan `export-browser`)
- (2026-09-12) 306/306, termasuk `shared-register` 12 yang baru (3 di antaranya menjalankan binari macOS).
- (2026-09-07) 294/294 dengan `rename-migration` 8 dan `design-tokens` 6. Ini run penuh pertama
  tanpa kegagalan: flaky `export-browser` yang lama tercatat ternyata bug toast (lihat di atas), bukan beban mesin.
- (sebelumnya) 241/242 dan 242/242 dengan `export-browser` flaky.
- `mac/`: `swift build` bersih; `./doctor.sh` ✓ sertifikat/tanda tangan/identifier/ikon (laporan izin butuh aplikasi dibuka).
- `npm run e2e` → PASS (headed, Chrome for Testing). `npm run release:gate` → CLEAR.
- `npm run smoke -- --crossos` → 26/26 Fase 1 + 9/9 lintas-OS.
- `npm run e2e:crossos` → 10/10. `npm run bench:bigfile --upload` → 5/5.
- **Tolok ukur lab 2026-09-05 22:42** (`bench-lab.py`, mlx-whisper large-v3-turbo, 50 sampel CC0):
  200 panggilan draft, **111/200 ≤ 500 ms (56%)**, min 62 / p50 485 / maks 2349 / rata 599 ms —
  snapshot 22 Agustus (0/16, p50 828) sudah usang. `BENCH-COMPARE.md` baris native: pass.
  Catatan: `bench-lab.py` rusak sejak sampel jadi MP3 (modul `wave` + bidang `text` hilang); diperbaiki
  dengan dekode ffmpeg dan sumber MT dari hasil ASR.
- `npm run e2e:native` → **GAGAL 3×, konsisten.** Status "Listening" tercapai (helper dipakai untuk draft),
  lalu Puppeteer gagal dengan `Runtime.callFunctionOn timed out` (protocolTimeout 180 dtk): **renderer halaman
  side panel berhenti merespons CDP** hanya di mode native — mode browser lulus di jalur yang sama. Yang sudah
  disingkirkan: sisi server (POST `/transcribe` dengan Origin ekstensi → 200, tak ada 403), dialog modal (tidak
  ada `confirm/prompt/alert`), loop gambar-ulang panduan (`onRecheck` hanya dari tombol). Pengukuran lag di
  app.html TIDAK valid — tab latar dithrottle ke 1 tick/dtk di kedua mode. Langkah berikut yang disarankan:
  jalankan E2E native dengan `--headed` + DevTools performance trace pada halaman panel, atau tambahkan
  `PerformanceObserver('longtask')` ke panel saat `?e2e=1`. Sampai itu, REL-03 = residual `accepted`.
- `npm run build` → bersih. Sapuan seluruh halaman lab: tanpa galat JS, tanpa overflow horizontal.

## Rename ke yraverageSubMin (2026-09-07)

Dua tahap. **Tahap 1** hanya nama tampilan (`89f83fc`). **Tahap 2** pengenal internal,
masing-masing dengan migrasi — inilah bagian yang perlu diingat:

| Pengenal | Lama → baru | Migrasi |
| --- | --- | --- |
| Kunci localStorage | `lts*` → `ysm*` | `src/lib/legacy-keys.js`, dipanggil di awal `minutes.js` **sebelum** konstanta membacanya. Nilai baru selalu menang; kunci lama dibuang. |
| Direktori state helper | `~/.localtranssub` → `~/.yraveragesubmin` | `_migrate_state_dir()` di `native/server.py`, jalan saat impor sebelum dependensi berat. `rename()`, mundur ke salin per berkas kalau beda volume. **Berisi notulen pengguna.** |
| Basis data IndexedDB | `local-transsub` → `yraverage-submin` | `migrateLegacyDb()` di `src/lib/export.js`; memindahkan handle direktori ekspor (izin folder yang tak bisa dibuat ulang kode). Memakai `indexedDB.databases()` supaya tidak malah membuat DB lama. |
| Host Native Messaging | `com.localtranssub.helper` → `com.yraveragesubmin.helper` | `src/lib/native-host.js` mencoba nama baru lalu mundur ke `LEGACY_NATIVE_HOST_NAME` **hanya** saat galatnya `not-installed`. `forbidden`/`crashed`/`timeout` dilempar apa adanya — mencoba nama lain di situ cuma menutupi galat sebenarnya. Installer membuang manifest lama setelah menulis yang baru. |
| Bundle id macOS | `com.localtranssub.app` → `com.yraveragesubmin.app` | **Tidak ada migrasi yang mungkin.** macOS menganggapnya aplikasi baru: izin mikrofon dan perekaman layar harus diberikan ulang. |
| Target Swift | `LocalTransSub`/`TransSubKit` → `yraverageSubMin`/`SubMinKit` | Direktori sumber ikut di-`git mv`; `swift build` bersih. |

`src/lib/native-host.js` adalah **satu-satunya** tempat `com.localtranssub` masih boleh muncul.
Dijaga `test/rename-migration.test.mjs` (8 tes), termasuk tes yang gagal kalau ada kunci
`lts*` baru diperkenalkan tanpa masuk peta migrasi.

## Design system: token bersama (2026-09-07)

`src/tokens.css` kini satu-satunya tempat skala jarak, tipografi, radius, gerak, dan
**tangga lapisan** didefinisikan. Warna sengaja tidak ikut: tiap permukaan punya temanya
sendiri. 39 definisi dipindah keluar dari `:root` `sidepanel.css`; 434 nilai literal di
tiga berkas CSS diganti token.

Yang perlu diingat:

- **`tokens.css` harus dimuat setiap halaman yang memuat stylesheet permukaan.** Kalau
  tidak, seluruh `var()` gagal **tanpa galat**: teks balik ke 16px, padding hilang. Ini
  sempat terjadi pada tujuh halaman harness di `test/`. Dijaga tes.
- **Tangga lapisan `--z-*`** menggantikan 25 angka mentah. Nilainya persis seperti
  sebelumnya — yang baru hanya namanya. Dua rung (40, 60) sengaja ditempati dua nama.
- **Penimpaan per permukaan diizinkan, tapi wajib berkomentar**: `minutes.css` menimpa
  `--radius-lg` (14px, bukan 12px) dan `sidepanel.css` menimpa `--z-sticky` (20, bukan 3
  — header lengketnya melekat ke seluruh area gulir, bukan di dalam kartu). Tes menolak
  penimpaan tanpa komentar.
- **Konversi literal → token tidak selalu aman.** `sidepanel.css` mendefinisikan ulang
  `--text-*` di media query compact dan `--radius-lg/xl` per reskin, jadi mengganti
  `12px` literal dengan `var(--text-sm)` di situ membuat nilainya ikut berubah responsif.
  Yang dikonversi hanya nilai yang resolusinya identik.
- Penamaan: `.iconbtn` → `.icon-btn`; `--ease-std` → `--ease-sharp`; `--ease-emph` →
  `--ease-emphasized`. Ketiga kurva easing **tidak** disatukan — nilainya memang berbeda,
  dan menyatukannya mengubah rasa animasi.
- Bukti tanpa regresi: gaya terhitung 13 properti pada 142 kelompok elemen di
  `minutes.html` dan `app.html`, dibandingkan dengan commit sebelum refactor → **0 beda**.

Dijaga `test/design-tokens.test.mjs` (6 tes).

## Register notulen di aplikasi macOS (2026-09-12)

Aplikasi macOS dulu hanya menampilkan judul dokumen bersama dan dua angka
("N keputusan · M tindak lanjut"). Sekarang ia menampilkan register penuh.

**Bug yang ditemukan lebih dulu, dan sudah diperbaiki:** `HelperSharedNotes.swift`
masih menunjuk `~/.localtranssub/notes.json` — jalur SEBELUM rename. Helper sudah
memindahkan direktorinya, jadi aplikasi macOS membaca berkas yang tidak ada lagi dan
notulen pengguna tampak hilang. Konsumen ini terlewat saat rename; sekarang ia membaca
jalur baru dan **mundur ke jalur lama** bila yang baru belum ada (pengguna bisa membuka
aplikasi sebelum helper pernah dijalankan).

Rantainya: Minutes Register → `meetingToDoc` → `POST /notes` → `_normalize_note_doc` →
`~/.yraveragesubmin/notes.json` → `HelperSharedNotes.swift` → `SharedRegisterView`.

| Lapisan | Perubahan |
| --- | --- |
| `src/lib/notes-sync.js` | Dokumen bersama naik ke **v2**: `items[]` (keenam tipe, `ref`, `topic`, `owner`/`org`, `due`, `status`, `priority`×`likelihood`, `review`, `confidence`, `tc`, `speaker`, `carriedFrom`, `metric`) + `meeting{}` (seri, seq, tipe proyek, ketua, peserta, cakupan agenda, stempel mesin). |
| `native/server.py` | `_normalize_items` / `_normalize_meeting_meta` memvalidasi dan membatasi (≤500 butir, tipe/status tak dikenal jatuh ke default, metrik tanpa nilai numerik dibuang). |
| `mac/…/HelperSharedNotes.swift` | Model v2 + `register` yang **menyusun ulang** butir dari `decisions`/`actions` untuk dokumen v1. |
| `mac/…/SharedRegisterView.swift` | Panel detail: kepala rapat, progres agenda, filter per tipe (hanya tipe yang berisi), baris butir dengan ref berwarna, pemilik, tenggat, status, jejak waktu, matriks risiko, metrik, penanda perlu-dicek. |
| `mac/…/RegisterProbe.swift` | `--register-probe` mencetak apa yang akan dirender sebagai JSON. |

Yang perlu diingat:

- **`decisions`/`actions` v1 SENGAJA tetap ditulis** walau `items` sudah memuatnya.
  Dokumen ini tinggal di disk pengguna; build macOS lama bisa membacanya kapan saja
  setelah build baru menulisnya. Dijaga tes.
- **Ambang `needsReview` ditegakkan di helper**, bukan dipercaya dari pengirim. Helper
  adalah satu-satunya titik yang dilewati semua penulis; kalau ambangnya hanya dihitung
  di sisi ekstensi, dokumen dari sumber lain lolos tanpa tanda meski keyakinannya rendah.
- **`homeDirectoryForCurrentUser` DAN `NSHomeDirectory()` sama-sama mengabaikan `$HOME`**
  (keduanya membaca catatan akun). `HelperSharedStore.homeDir` karena itu mendahulukan
  `$HOME` — launchd memasangnya ke home yang sama saat aplikasi dibuka dari Finder, jadi
  produksi tidak berubah, tapi jalurnya bisa diarahkan dari shell dan tes.
- **`YSM_STATE_DIR` kini dihormati sisi macOS juga**, sama seperti `native/server.py`.
  Sebelumnya pengguna yang memindahkan direktori state-nya kehilangan notulen di aplikasi ini saja.
- Dekoder Swift sengaja toleran (`try?` di setiap field), jadi field yang diganti nama
  **tidak melempar galat** — ia diam-diam menjadi kosong. `test/shared-register.test.mjs`
  memaku nama fieldnya dan menjalankan `--register-probe` pada binari yang benar-benar
  dibangun (dilewati bila `swift build` belum pernah dijalankan).
- `docs/NOTES-V2-SPEC.md` sengaja tidak diubah: itu analisis bertanggal, bukan dokumentasi
  perilaku sekarang; jalur lama di sana adalah keadaan saat analisisnya ditulis.

**Diverifikasi dengan mata (2026-09-12).** Aplikasi dijalankan dari binari debug dengan
`YSM_STATE_DIR` menunjuk direktori contoh, lalu jendelanya dipotret `screencapture -l <windowid>`.
Melihat rendernya menemukan tiga hal yang **tidak terlihat dari probe maupun tes**:

1. **Wordmark masih "yraverage·Sub"** — pil di `Brand.swift` tertinggal saat rename, padahal
   `accessibilityLabel`-nya sudah "yraverageSubMin". Kini "SubMin".
2. **Baris filter meluber** di lebar jendela ±520 px: label "Tindak lanjut" membungkus jadi dua
   baris. Kini `ScrollView(.horizontal)` dengan chip `lineLimit(1)` + `fixedSize`.
3. **Nama pemilik tercetak dua kali** ("Alya Rahman · PMO · Selesai · Alya Rahman") karena
   `src.speaker` sering orang yang sama dengan `owner`. Pembicara kini dilewati bila sama.

Tab bukan state yang tersimpan, jadi panel Notes hanya bisa dicapai dengan mengklik. Ditambahkan
flag `--tab live|file|notes` supaya tangkapan layar QA bisa dilakukan tanpa kontrol layar penuh.

**Build bundel `.app` diblokir: tidak ada sertifikat penanda tangan** di keychain mesin ini
(`security find-identity -v` → 0 identities). `build-app.sh` sengaja menolak build ad-hoc karena
identitasnya berubah tiap rebuild sehingga macOS diam-diam mencabut Screen Recording. Perbaiki
sekali dengan `cd mac && ./make-signing-cert.sh`. Untuk memeriksa UI notulen sertifikat tidak
diperlukan — jalankan binari debug langsung.

**Bundel `.app` di disk masih bernama lama.** `mac/build/yraverageSub.app` adalah artefak
sebelum rename; sumbernya sudah `APP_NAME="yraverageSubMin"`. Jalankan `cd mac && ./build-app.sh`
untuk menghasilkan bundel bernama baru (skrip itu mem-*pkill* instans yang sedang jalan).

## Upgrade ala Meetily — Tahap 1: kerangka (2026-09-16)

Keputusan pengguna (AskUserQuestion): **struktur Meetily, brand kita** (teal menggantikan biru
sebagai satu-satunya warna interaktif; merah/oranye/hijau status tetap) · **sidebar rapat dari
register bersama + tulis balik ke helper** (Tahap 2) · **dokumentasi lewat generator**
(Docusaurus/Mintlify, Tahap 4). Sumber desain: `Meetily Design System.zip` (dibangun dari sumber
Meetily 0.4.1) — diekstrak ke scratchpad sesi; token diterjemahkan ke `DesignTokens.swift`.

Berkas baru di `mac/Sources/yraverageSubMin/`: `DesignTokens.swift` (warna dinamis terang/gelap,
radius 8/6/4, shadow 2 tingkat, gerak 150/200/300, `DSButtonStyle`, `DSCallout`, `DSStatusDot`),
`AppShellView.swift` (akar jendela: sidebar + konten + bilah status; `SettingsPage`, `AboutSheet`),
`SidebarView.swift` (256/64 px, pencarian dengan baris "Match:", daftar rapat dari
`HelperSharedStore`, kaki Start Recording/Settings/About), `RecordingPill.swift` (pil mengambang +
`RecordingStatusBar` `Recording • MM:SS`), `HomeView.swift` (subtitel langsung: toolbar Copy/Export/
Source/Language popover, callout izin, `ReadingColumn` 750 px, `TranscriptSegmentView`),
`FilesView.swift`, `MeetingView.swift` (kepala + register tertanam + `SharedNoteExport` TXT/MD).
**Dihapus:** `MainView.swift` (pemilih tab bersegmen) dan data contoh `MeetingNotesStub` di
`NotesView.swift` — sidebar hanya menampilkan rapat yang benar-benar ada.

Pemetaan fitur lama → baru (tidak ada yang hilang):
- LiveView: Source/Refresh → popover "Capture source"; Spoken/Translate/Into/dual-line → popover
  "Languages"; Start/Stop → pil + tombol sidebar + ⌘⇧S menu bar; Export → toolbar; catatan
  terjemahan + Install fast model → callout info; galat → callout warning; transkrip → kolom baca.
- NSToolbar Start/Stop + status di `MainWindow` **dibuang** (kendali kini selalu terlihat di sidebar
  dan pil); jendela 1100×720 (min 900×600), `fullSizeContentView`, bilah judul transparan.
- `UIState.tab` tetap ada sebagai jembatan (`--tab live|home|file|files|notes|meeting|settings`);
  rute sebenarnya `AppRoute`. Prefs baru: `sidebarCollapsed`, `transcriptPaneRatio`, `onboardingDone`.
- Tambah keputusan/tindak lanjut & ringkasan otomatis (dulu hanya di data contoh) **kembali di Tahap 2**
  pada data sungguhan bersama jalur tulis; ekspor sudah bekerja pada dokumen bersama.

Yang perlu diingat:
- `@State` tetap tak tersedia (build CLT) — semua state di `UIState`/`NotesViewState`; animasi
  (denyut titik, batang aktivitas, jam) memakai `TimelineView`, bukan state.
- Batang meter di pil **bukan level audio** — Meetily pun mengacaknya tiap 300 ms; dinamai
  "indikator aktivitas". Tidak ada tombol jeda karena sesi tidak punya keadaan jeda.
- Tangkapan layar QA: jalankan binari debug dengan `YSM_STATE_DIR=<fixture> --tab <rute>`;
  `-NSRequiresAquaSystemAppearance YES` memaksa mode terang; `-sidebarCollapsed YES` (argumen
  NSArgumentDomain) memaksa rail terlipat. **Matikan instans lama dulu** (`pkill -f
  Products/Debug/yraverageSubMin`) — satu tangkapan sempat tertukar dengan proses sesi sebelumnya.
- Popover "Capture source" **sekali** terlihat terbuka sendiri saat peluncuran; tidak terulang pada
  tiga titik waktu dan peluncuran baru. Belum dijelaskan.
- `export-browser` gagal sekali (batas 32 dtk) saat suite berjalan bersamaan dengan build Swift +
  peluncuran aplikasi; 3/3 lulus ~2,6 dtk saat sendirian. Beban mesin, bukan regresi.

## Upgrade ala Meetily — Tahap 2: workspace rapat + jalur tulis (2026-09-16)

- **Dokumen bersama membawa `transcript[]`** (`{t0,t1,source,translation}`, ≤3000 baris,
  `_normalize_transcript` di helper). Dokumen dari ekstensi tidak punya → kosong, bukan galat.
- **`HelperClient.swift`** — POST/DELETE `/notes`, POST `/notes/generate` (heuristik helper yang
  sudah ada). Hanya `Data` yang menyeberangi batas actor: `[String: Any]` **tidak Sendable** di
  Swift 6 dan build gagal dengan "sending 'json' risks causing data races" — serialisasi di
  `AppController`, klien menerima/mengembalikan `Data`.
- **`HelperSharedStore.upsertLocally/removeLocally`** — cadangan saat helper mati; aturan sama
  dengan helper (ganti per id, sisip depan, ≤50); dokumen lain disalin sebagai dict mentah supaya
  field yang tak dikenal Swift tidak hilang. `SharedNoteDoc.json`/`SharedNoteItem.json` adalah
  encoder-nya; `items` selalu diisi dari `register`, jadi dokumen v1 yang disunting naik ke v2.
- **Stop → rapat tersimpan** (`AppController.finishMeeting`): id `MOM-MAC-<epoch>`, transkrip
  dari `session.lines`, draf summary/decisions/actions dari `/notes/generate` bila helper hidup,
  lalu rute pindah ke rapat itu. Sesi tanpa baris tidak membuat rapat.
- **Mutasi**: `renameMeeting`, `deleteMeeting`, `addItem`, `setItemStatus`, `removeItem`,
  `generateNotes` (butir draf AI diberi confidence 0,6 → helper menandai "perlu dicek").
- **UI**: `MeetingView` = split transkrip | register (rasio 0,30–0,50 lewat `DragGesture` di
  `coordinateSpace("split")`, tersimpan `Prefs.transcriptPaneRatio`); toolbar register: Generate
  notes (`.dsAI`), + Decision/Action/More; menu konteks butir (Mark done/Reopen, Delete) lewat
  callback opsional `SharedRegisterView(onToggle:onDelete:)`; sidebar: menu konteks Rename…/Delete…;
  `RenameSheet` + alert hapus dengan kalimat akibat.
- **Probe**: `--register-probe --upsert <json>` / `--remove <id>` menjalankan jalur tulis cadangan;
  `transcriptLines` ikut dilaporkan. Tes `shared-register` kini 15.
- Bundel `mac/build/yraverageSubMin.app` **sudah bisa dibangun**: `make-signing-cert.sh` dijalankan
  (sertifikat self-signed "yraverageSubMin Dev" di keychain login); bundel lama `yraverageSub.app`
  dihapus.

## Upgrade ala Meetily — Tahap 3: onboarding + Settings bertab (2026-09-16)

- **`OnboardingView.swift`** — 4 langkah (Welcome → Setup overview → Translation models →
  Grant permissions → Finish Setup), overlay di atas seluruh kerangka selama
  `Prefs.onboardingDone == false`. **Kunci itu baru dan default `false`, jadi pengguna lama
  juga melihatnya sekali** — "Skip for now" selalu ada di setiap langkah. Langkah "Models"
  sengaja tidak mengunduh ASR (bawaan macOS); ia memakai `LanguageStatusModel` +
  `LanguagePackInstaller` untuk pasangan terjemahan yang dipilih.
- **`SettingsPageView.swift`** menggantikan `SettingsView` sebagai isi: tab bergaris-bawah
  (`matchedGeometryEffect` untuk garisnya), `SettingsCard` (judul/deskripsi kiri, switch/tombol
  kanan), `PermissionRowView`. Setiap kendali lama dipetakan satu-satu — daftarnya ada di komentar
  kepala berkas. Tambahan yang tak ada sebelumnya: kartu **Data storage locations** dengan
  "Open Folder" ke `HelperSharedStore.stateDir` (menghormati `YSM_STATE_DIR`).
- `SettingsView.swift` (jendela ⌘,) kini hanya pembungkus `SettingsPageView(showHeader: false)`
  760×560 — satu sumber, dua pintu. Jendela itu perlu `.languagePackHost`-nya sendiri.
- **Argumen QA**: `-onboardingDone NO -onboardingStep 3`, `--tab settings -settingsTab 4`
  (NSArgumentDomain; `UIState` membaca `UserDefaults` sekali di awal, tidak menulis balik) —
  `--tab onboarding` juga memaksa overlay muncul. Tangkapan layar: 4 langkah + 5 tab, gelap dan
  terang, semuanya utuh di 1100×720.
- Yang **belum** dipindah karena memang tidak ada di app lama: Meetily "Recordings" (kita tidak
  menyimpan audio — itu klaim privasi, bukan kekurangan), "Summary model provider" (ringkasan
  kita heuristik lokal di helper).

Sisa tahap: **4** dokumentasi lewat generator (`docs/`), lalu rebuild bundel.

## Catatan yang perlu diketahui

- Paket CWS (`store/releases/yraverage-submin-1.1.1.zip`, 31 MB / 114 MB tak terkompresi) mengirim
  ONNX Runtime **dua kali**: `ort/` (20 MB) dan `vad/ort/` (5 varian WASM, ~75 MB). Bukan blocker
  rilis, tapi peluang pemangkasan ±60 MB bila VAD dibuat memakai runtime yang sama.
- `store/yraverage-submin-1.0.0.zip` dan `1.1.0.zip` masih ada di root `store/` — jangan diunggah;
  `SUBMIT.md` sudah memperingatkan. Belum dihapus karena itu artefak rilis.

- Installer Windows, `run.bat`, dan panduan Win/Linux **belum pernah dieksekusi di Windows**.
  Jalankan `npm run smoke:crossos` + `npm run e2e:crossos` di mesin sungguhan sebelum rilis.
- `npm test` mencakup `test/*.test.js` juga. Jangan kembalikan globnya.
- `app.html` satu-satunya permukaan yang diminta pengguna untuk selalu bisa dijalankan
  (`http://127.0.0.1:8799/app.html`). Verifikasi UI lewat sana.
- Sync: `sync --if-changed --plan` (metadata saja). **Jangan** jalankan final `sync` sampai
  seluruh task plan selesai.

## Island 1.2.1 dan merge burbot (2026-11-09)

- `bedc871` menggabungkan cabang VPS `burbot` (Tide build 1-6). T8 (reskin Tide panel samping) **masih belum di-commit di VPS** (`/home/dev/orca/workspaces/yraveragesub/burbot`); worker di sana terblokir: preview `submeetly-dev-web` mati (butuh restart root) dan memori VPS penuh oleh sesi Sonnet lama.
- `a1f69e0` Island 1.2.1: "Open Minutes register" membuka `minutes.html` lewat `chrome --app=` (lalu Edge, lalu browser bawaan) — jendela sendiri, register localStorage Chrome tetap sama.
- Installer: `island/dist/yravgSubMeetly-Setup-1.2.1.exe` (27,5 MB, sha256 6bc51a90…0557). Di Git Bash, `ISCC /D…` rusak oleh konversi path — jalankan ISCC dari PowerShell. Biner rilis di `E:\cargo-target\sm-desktop\release`.
- `npm test` di laptop: 521 / 513 lulus / 0 gagal / 8 dilewati, dengan lingkungan: `python3` shim di PATH, `PYTHONUTF8=1` (lab-server.py mencetak `→` dan crash di cp1252 saat stdout pipa), `PUPPETEER_EXECUTABLE_PATH` ke Chrome 154 di cache puppeteer (folder 152 tanpa chrome.exe), engine debug yang segar (`engine-rs/target/debug` basi dan terkunci proses).
- `main` sudah di-push ke GitHub. GitHub melaporkan repo pindah ke https://github.com/yravg/yravgSubMeetly.

## Windows app 1.2.2 → 1.2.3 (2026-11-10, sesi lead + tim agent)

- **Terpasang di laptop pemilik: 1.2.3** (`island/dist/yravgSubMeetly-Setup-1.2.3.exe`, sha256 f57cb352…7e76), dibangun dari salinan bersih `2f5fd4c` (`git archive` ke `C:\smv-<sha>`, node_modules di-junction) — tes JS 546/555 lulus (1 gagal hanya karena salinan tanpa `.git`, `setup-docs`), engine semua lulus, poni-core 517, poni 288. Biner rilis: `C:\cargo-target\rel122\release`.
- Isi utama sejak 1.2.1: island menangkap suara PC (WASAPI loopback) → `/draft` → pil; Stop menyimpan rapat (`MOM-WIN-*` + draf `/notes/generate`); lirik bersinkron diterjemahkan; Settings: Captions and languages, Models (katalog 7 model, unduh dengan progres, folder per model + pindah drive), bahasa bersama di engine `/ui-prefs` (`srcLang`/`tgtLang`); Kalender ICS (engine `/calendar*`, halaman Calendar island, pemberitahuan rapat berikut); fitur ISL-005 dipulihkan (Prayer, Downloader, Japanese readings, data add-on dibundel di installer); jendela aplikasi `app.html` memuat seluruh panel ekstensi lewat `src/web-host.js`; engine: unduhan hanya lewat `POST /models/pull`, `/draft` tak pernah menunggu terjemahan (`translateState`), cache HF selalu `%USERPROFILE%\.cache\huggingface\hub` (dulu jatuh ke `C:\tmp` tanpa `HOME`).
- Bawaan model: `openai/whisper-base` + `Qwen/Qwen2.5-0.5B-Instruct`. **0.5B menjawab dalam bahasa yang benar tapi arti Indonesia sering salah** ("sonnig" → "dingin"); untuk Indonesia pakai 1.5B/3B (unduhan 1.5B macet di 166 MB saat diuji, jaringan ~0,3 MB/s).
- Belum dilihat di layar: picker folder terbuka, keadaan "loading" terjemahan, baris terjemahan non-Inggris di pil; tes captions di jendela aplikasi memakai `getDisplayMedia` tiruan.
- Kunci uji di laptop ini: `python3` shim (scratchpad `bin`), `PYTHONUTF8=1`, `PUPPETEER_EXECUTABLE_PATH` Chrome 154, `SUBMEETLY_ENGINE_BIN` engine segar; ISCC dari PowerShell (Git Bash merusak `/D…`).
- Dibereskan 2026-11-10 (disetujui pemilik): cache `E:\cargo-target` sm-surface, sm-s5, sm-s5-island, sm-restore, sm-qa, sm-engine dihapus (25,5 GB; E: 3,7 → 27,3 GB bebas); worktree `E:\dev\sm-lead` dilepas (cabang `yravg/lead-fixes` sudah ada di `origin/main`, isinya hanya berkas terhapus); `origin` kini `https://github.com/yravg/yravgSubMeetly.git`. Cache sm-calendar/sm-calendar-island sedang dipakai build lain, jangan dihapus. Folder sisa Orca sm-addins2/desktop/s5 tidak ditemukan di `E:\dev`.

## Island 1.2.4: kalender lambat + caption otomatis (2026-11-10)

- **Paste link kalender gagal diam-diam.** Tautan ICS Outlook pemilik (450 KB, 187 VEVENT) butuh 20–46 dtk di jaringan ini. Engine memutus setelah 20 dtk ("did not answer in time"), island setelah 4 dtk (`os error 10060`, hanya tercatat di `poni.log`). Kini `FETCH_TIMEOUT` engine 60 dtk, `calendar::call` island menunggu 75 dtk untuk POST (`LINK_WAIT`), dan pil menulis "Reading your calendar…" selama menunggu. Parse-nya sendiri 17 ms — bukan masalah. Tautan pemilik sudah ditambahkan ke engine terpasang (16 acara minggu ini, semuanya punya join link).
- **Caption tidak muncul** karena memang tidak pernah dinyalakan: `captions_on` tidak ada di `settings.json`, dan `poni.log` tak punya satu pun baris capture. Engine sendiri sehat (`/draft` dengan ucapan SAPI → teks benar, 18 dtk dingin). Baru: `Settings.auto_captions` (default true) + `poni_core::capture::Auto` — caption mulai saat media non-musik diputar (`captionable_app`) atau rapat kalender ber-join-link sedang berjalan (`meeting_now`), berhenti 90 dtk setelah alasannya hilang. Start/Stop manual tidak diganggu; start yang gagal tidak diulang terus. Baris Settings › Speech "Start captions by themselves".
- **Disk C: penuh** (32 KB bebas saat mulai, 1,5 GB setelah sesi lain beres-beres). Build rilis tetap di `C:\cargo-target
el122`; tes debug di `E:\cargo-target\sm-calendar*`.
- `engine-rs/engine/tests/zz_local_ics.rs` berisi satu baris komentar — sisa repro; hapus (penghapusan diblokir hook di sesi ini).
- Terpasang di laptop: **1.2.4** (`island/dist/yravgSubMeetly-Setup-1.2.4.exe`, sha256 9fb1b3f2…f259). Belum dilihat di layar: caption otomatis saat YouTube diputar, pesan "Reading your calendar".

## Island 1.2.5: rapat di pil tanpa Chrome (2026-11-10)

Fitur besar; status per langkah ada di `docs/handoff/pill-meetings.md`, rencana + 50 skenario di `docs/roadmap/pill-meetings.md`.
- Terpasang di laptop: **1.2.5** (`island/dist/yravgSubMeetly-Setup-1.2.5.exe`, sha256 bc1e4ff7…f0f1). Diverifikasi langsung: `/draft?tgt=none` → `translation:""`, `translateState:"off"`; `/calendar?from=` 7 hari lalu → 30 acara.
- **Jebakan:** menjalankan installer `/reopen` dari shell sesi agen membuat island + engine mewarisi sandbox shell itu → engine tidak bisa membaca `~/.cache/huggingface` (`/models` cached = [], `/draft` 409 `model-not-downloaded`). Pasang tanpa `/reopen`, lalu buka lewat `explorer.exe <path exe>`. Dari Git Bash, argumen `/VERYSILENT` diubah jadi `C:/Program Files/Git/VERYSILENT` (wizard muncul dan menunggu) — jalankan dari PowerShell.
- `engine: norm_lang` mengubah `tgt=none` jadi `en`; kini `target_lang` menjaga `none`.
- Belum diklik di layar: pager, Paste transcript dengan salinan Teams asli, pop-up "Captions on", daftar Earlier, Join → Teams.


## Island 1.2.6: Tide shell as drawn (2026-11-10, lead + four VPS Sonnet workers)

- Installed on the owner's laptop: **1.2.6** (`island/dist/yravgSubMeetly-Setup-1.2.6.exe`, 32.5 MB, sha256 86052de7…9708), built from adebbe7 + version bump; release cache `E:\cargo-target\rel-e`, TMP/TEMP on `E:\orca\tmp\rusttmp` (C: full: the linker fails with LNK1102 out of memory when the page file cannot grow).
- Content: canvas boards A01-A10 built as drawn (Today, Live captions, Minutes native page, Modern register rest, History and Files, Settings and Helper, All features with native add-in rows, Developer area, Plans, states), light by default, side panel default Tide, engine `POST /ask` (seen streaming a real Qwen answer on this laptop). Status per step and what still differs: `docs/handoff/tide-shell.md`; per-board reports in the VPS worktrees `/home/user/dev/yravgSubMeetly/wt/tide-*/.ref/REPORT.md`.
- Checks: laptop `npm test` 658 pass / 0 fail / 8 skipped; engine fmt, clippy -D warnings, all tests (-j 1). Shell pages after the last merge: targeted files green on the VPS; full suite not rerun after tide-pages round 2.
- Install: PowerShell, `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS`, no `/reopen`; start with `explorer.exe` (agent-shell sandbox otherwise hides the model cache).
- Known: app footer still says v1.1.1 (extension manifest version, not the island version); `yravgSubMeetly.exe` ProductVersion resource reads 0.2.26.

## Island 1.2.7: Join, Today month grid, Minutes (2026-11-10)

- **Join did nothing.** `shell::open` refuses any scheme but http(s); Join handed it `msteams:/l/...`, logged as `open refused (unsupported scheme)` in `poni.log`. New `shell::open_teams(app, web)` accepts only `msteams:/l/` links (`teams_link_ok`, tested) and falls back to the https link.
- **Today page** (`PageKind::Calendar`, title "Today"): month grid ported from Oyenza Studio `crates/poni/src/pages/today.rs` `draw_weeks_grid` into `pages/calendar.rs` `month_grid`; shown when the page body is at least 640 px wide. A day click sets `AppState::calendar_day`; the list then shows that day, ended meetings keep only Notes. `calendar::window_path` now asks `from` 7 days back `to` 36 days ahead (engine caps 62).
- **Meeting tab renamed Minutes** (`PageKind::title`, `hkit::STEPS`, tray menu). The meeting page's own pager still says "Meeting 2 / 14".
- Installed on the laptop: **1.2.7** (`island/dist/yravgSubMeetly-Setup-1.2.7.exe`), island exe built in `E:\cargo-target\sm-calendar\release`, engine copied unchanged from the 1.2.6 install. Tests: poni-core 289, poni 531 pass.
- Not seen on screen: the island window is left out of screen capture, so the grid and a Join into Teams were not checked by screenshot. Engine verified to return 77 meetings for the 5-week window.
- `island/crates/poni/build.rs` has an accidental `cargo fmt` reflow from this session (default width), left uncommitted; revert it with `git checkout -- island/crates/poni/build.rs`.
- **1.2.8 (same day):** grid never showed in 1.2.7: `Settings::expanded_width` is 620, body about 590, below the 640 threshold. `GRID_FROM_W` now 480; rows narrower than 520 (`TIME_COLUMN_FROM_W`) drop the time column and lead the subtitle with the time. Installed `island/dist/yravgSubMeetly-Setup-1.2.8.exe`.

## Island 1.2.9: caption settings while captions run (2026-11-10)

- Spoken language, Translate into and Translate captions changed in Settings (or the pop-up's Translate pill) now reach running captions from their next 4 s window: `CaptureService::set_langs` (shared languages read before each `/draft`), `Services::capture_langs`, `App::retune_captions`. Before: Translate captions did nothing until a restart; each language +/- stopped and reopened the WASAPI device (up to 800 ms on the UI thread). Commit 6ea3ea3, installed `island/dist/yravgSubMeetly-Setup-1.2.9.exe` (sha256 ba184be5…ef2f). poni tests 289 pass.
- Clippy `-D warnings` fails on the current stable toolchain (1.99) with 9 pre-existing lints in poni-core (`is_multiple_of`, `as_chunks`), not from this change.
- Next big feature: Media / Meeting tabs with live minutes and quick caption settings on the pill. PRD `docs/roadmap/pill-media-meeting.md`, handoff `docs/handoff/pill-media-meeting.md`; canvas in progress before any build.

## Island 1.3.12: model lights, download bar, ModelScope (2026-11-11)

- PR #8 merged (`5e0d1a2`). Andon light per model row (green on device, yellow downloading, orange part there, red failed, grey absent), yellow bar while downloading, red failure notice 15 s, failure reason in `%LOCALAPPDATA%\yravgSubMeetly\poni.log` (`models: download <id> from <source> failed: ...`). Settings › Models › Downloads › Download from: Hugging Face or ModelScope; engine `POST /models/pull {source}`.
- Installed on the laptop: 1.3.12 (`island/dist/yravgSubMeetly-Setup-1.3.12.exe`, sha256 8dfa3350…b428). Live check with the release engine: Qwen3-0.6B GGUF from ModelScope about 4.7 MB/s, finished; OPUS-MT pairs are not on ModelScope (no safetensors).
- Build note: D: is exFAT (no hard links); run engine tests with TMP/TEMP on E: or `locations::a_probe_writes_cleans_up_and_reports_links` fails. Use `-j 2`/`-j 4` (C: full, page file cannot grow).
- Details: `docs/handoff/pill-media-meeting.md` row 4.10.

## Mac app window, tab order, audit loop (2026-11-12)

- **Island (all platforms):** header tabs drag to reorder (`Settings::tab_order`); Settings › Tabs saves named orders (`tab_templates`, "Template N"), steps/applies, resets, deletes. Settings is a fixed slot right after the last tab; tab slots narrow (min 22 px) so the clock always keeps the right edge. Live caption lines carry `speaker` "You"/"Others" from the source or the louder side (`poni_core::capture::who`). Windows-only `services/capture.rs` edit was not compiled on the Mac.
- **Mac main window:** the island menu's "Open yravgSubMeetly" / "Open Minutes register" open `/app/app.html` / `/app/minutes.html` in a WKWebView window (`island/crates/poni/src/mac/services/webwindow.rs`), not a browser and not the SwiftUI app in `mac/`. The bundle carries the built pages at `Contents/Resources/app` (`EXTENSION_DIR=<repo>/dist` for `island/tools/make_mac_app.sh`; the release workflow builds them). The delegate supplies NSAlert for alert/confirm/prompt, a Save panel for blob downloads, link routing, standard Edit/Window menus, remembered frame. Web data (register localStorage) lives in this app's own store, not Chrome's. Not tested in the window: mic access, drag-and-drop of files, Print/PDF.
- **Install gotcha:** `ditto` merges; move the old `/Applications/yravgSubMeetly.app` aside before copying a new bundle or the seal breaks.
- **Audit loop:** `minutes.css` top bar now collapses labels at 1360 px and never overlaps (checked 1180/1100/1000/900/760). A11y (aria-labels, one focus ring, reduced motion, contrast), plural forms, platform-neutral copy, "On this device" storage label, labelled panel buttons, empty-issue guard, duplicate "Captions show on" pill strip removed. 3 of 10 reviewer findings were false positives (verified). Workers used: Gemini 3.8 Flash via `agy`, DeepSeek via `opencode` (free tier ran out; connect OpenCode Go to continue).
- **Open design decisions (not changed):** internal theme names (Klasik/Coretax/Modern), 12 buttons in the app's Minutes toolbar, Issue MoM enabled with an empty register (now only warns), "Notes and glossary" naming, sidebar count badge on All features.

## Themes, Minutes toolbar, Mac window gaps (2026-11-12, later)

- **Themes are palettes over the one Tide structure.** `scripts/gen-palettes.mjs` (`npm run palettes`) writes `src/palettes.css` and `src/lib/palettes.js` from its SPEC: Tide plus Teal, Azure (was Coretax), Violet (was Modern), Sunset, Rose, Sand, Slate, Citrus; light, dark and system-dark for the shell and side panel, and dark / `data-theme="paper"` (was `coretax`) for the Minutes register. The generator fails if any text pair is under 4.5:1; `test/palettes.test.mjs` checks it again and that the generated files are in sync. The choice lives in localStorage `ysmPalette` (+ `ysmPaletteSet` when picked by the person; an explicit pick beats the helper's shared copy). Old reskin values map: yraverage->teal, coretax->azure, modern->violet (`LEGACY_PALETTE`, `LEGACY_RESKINS`; engine `UI_RESKINS` extended, engine not rebuilt in this session). Pickers: Settings gallery (cards with live preview, ring + check on the chosen one) and a Palette section in the Modern Minutes appearance popover.
- **App Minutes toolbar:** one row (meeting, Add item, Export, Issue MoM as the only primary, More menu with Draft options, Library, Training, Apply correction, the other register, header, layout). Tests updated.
- **Island and Add-ins pages** no longer show the Settings dialog around their pane (`solo=1` -> `data-shell='solo'`).
- **Mac window:** microphone permission for the app's own origin and `window.print()` (system print panel / save as PDF) are handled in `webwindow.rs`. Compiled, not clicked through on screen (the display kept sleeping and a system-audio permission prompt was pending).
- **Signing:** ad-hoc builds change identity every time, so macOS re-asks for system audio after each install. For installs on this Mac re-sign with the stable local cert: `codesign --force --deep --sign "yraverageSubMin Dev" /Applications/yravgSubMeetly.app` (designated requirement = `com.yraverage.submeetly` + the cert), after which the grant survives updates.

## Pill Minutes: transcript + Open Minutes app (2026-11-12, PR #20 merged)

- `pages/meeting.rs`: a record's header has **Transcript N** (`RecordsUi::transcript`, scroll in `transcript_scroll`, reset on record change) and **Open Minutes app** (`Command::Menu(MenuCmd::OpenMinutes)`, also on the list head in `records.rs` when the chips leave room). Transcript sits beside the items from `SPLIT_FROM_W` 760 px, replaces them when narrower (the Mac pill is ~620 px, so it toggles there).
- Seen on this Mac (installed build): buttons, transcript view, Open Minutes app opened the register window. Not seen: the side-by-side layout, a long scrolling transcript. Windows not compiled.

## Brand: Kasi, the landing page and the icon set (2026-11-15, branch brand/mascot-landing)

- **Kasi** (a Sulawesi tarsier) replaces Bud (yravgBuds) as the yravgSubMeetly mascot, chosen after two critic rounds against 2026 top-chart mascots (Meta Muse's pill mascot, Focus Friend). Source of truth: `site/kasi.js` (`Kasi.svg(opts)`, `Kasi.icon(size)`); exports via `node site/brand/export.cjs`. Rules, poses, expressions, size ladder, motion: `site/brand/index.html`. Design record: `DESIGN.md`; product facts the copy relies on: `PRODUCT.md`.
- **Landing page** `site/` (static, EN/ID, no build): two-column hero with the live call demo (chips are the call's toolbar), Meet Kasi, features, privacy, customise, download, FAQ. Version, sizes, links and SHA-256 come from the GitHub releases API with a v1.4.5 fallback; the download count shows only from 500 (`MIN_COUNT`).
- **Icons** `site/brand/icons/` (`node site/brand/icons/build.cjs`): PNG 16-1024 (small-size variant at 16-32), `.ico`, `.icns`, preview page with the current icons as the before; share image `site/assets/og.png` from `site/brand/og.html`. Wired into the app in 1.4.6 (next section).
- Privacy copy is "by default": the app has optional cloud translation (11 providers, off by default, `island/docs/translation-providers.md`) and YouTube CC uses the browser's YouTube sign-in via yt-dlp (1.4.5); the FAQ says both. The Mac DMG is universal (release workflow + `lipo -create`); this Mac's local install is arm64 only.
- **Published** (owner approved 2026-11-15): https://yravg.github.io/yravgSubMeetly/ via `.github/workflows/pages.yml` (Pages source = GitHub Actions; deploys `site/` on pushes to `main` that touch `site/`). Everything in `site/` is public, `brand/` included.
- Not done: self-hosted fonts. (Kasi inside the app: 1.4.6, next section.)

## Island 1.4.6: Kasi in the app (2026-11-15, branch feat/kasi-in-app)

- **Pill resting style "Kasi"** (was Eyes): `IdleStyle::Kasi`, still stored as `"eyes"` (`#[serde(rename = "eyes", alias = "kasi")]`) so old and new copies read each other's settings. Geometry in `island/crates/poni-core/src/kasi.rs`: the head mark of `site/kasi.js` (`Kasi.svg({ pose: 'mark' })`) ported number for number, ellipses as cubics, unthemed flat colours; `kasi::svg()` exports it (`KASI_SVG_OUT=<file> cargo test -p poni-core --lib kasi`) and a 50 % overlay on kasi.js showed no difference. Motion: blink 120 ms on a fixed uneven 2.4-6 s sequence, one ear twitches up 7 degrees (0.38 s, frames only while it moves) every 7-13 s; one-shot wakes via `kasi::next_change` in `activities::next_wake`. Drawing glue `island/crates/poni/src/kasi.rs` (28 px mark). Pill/Paper: mark + time, 100 px (24 h) / 128 px (12 h) wide (`pill/idle.rs`); Classic/Glass: mark + time centred (`activities.rs`); notch: Kasi peeks beside the camera where the eyes did (`mac/notch.rs`). Eyes follow the pointer while it hovers. Seen in `poni --render` (pill, paper, classic, with and without notch).
- **Icons:** `node island/installer/make_art.cjs` (replaces `make_art.py`) copies `site/brand/icons/yravgSubMeetly.ico` to `installer/art/yravgsubmeetly.ico` and `crates/poni/res/poni.ico` (exe + tray), the 256 PNG to `installer/art/`, and draws the wizard images from kasi.js (Kasi hanging under the pill on `#0C0B09`, wordmark, "Every word, right where you look.") and the small corner icon. The release workflow makes the `.icns` with `iconutil` from `site/brand/icons/yravgSubMeetly.iconset` (`tools/make_mac_icon.py` removed). Headless Chrome must run outside the agent sandbox; the wizard words load Gabarito/Figtree from Google Fonts.
- **App window:** `src/lib/kasi-art.js` maps states to stickers (SMIL SVG in `<img>`) and still poses for reduced motion: ready = idle, welcome = listening, empty = dozing, thinking = thinking, done = got it. Copies live in `src/kasi/` (built to `dist/kasi/`), `test/kasi-art.test.mjs` keeps them byte-equal to `site/` and checks each sticker's head placement (`STICKER_HEAD`), which sizes the picture (`--kasi-zoom`) and drops it so the chin rests on the ask bar (`--kasi-foot`). `src/tide/` (otter art) removed; Minutes register and side panel empty states use the dozing sticker (still under reduced motion), the register wordmark the Kasi mark, `app.html` the mark and the small app icon as favicon. Errors keep no mascot.
- **Ask Tide stays named Ask Tide:** the brand says Kasi never talks, so the assistant cannot become "Ask Kasi"; its typing row now shows the sparkle and "Thinking…". Renaming the assistant is an owner decision. "Tide" is still the default palette's name.
- Tests: poni-core 649/649 (outside the sandbox; inside it the 15 phonedrop/pairdrop socket tests fail with EPERM), poni 225 + 3 ignored on the Mac, `kasi-art` 5/5, app-shell/minutes-register-tide/sidepanel-tide/ask-tide-ui 58/59. The failing `app-shell` "lonceng" (bell count) test fails the same way on unchanged main (date-dependent), not from this change. Windows-only code (`tray.rs` label + test) was not compiled on the Mac; the shared drawing uses `Canvas::path`/`unthemed`, which exist with the same signatures in the Windows `gfx.rs`.
- **Rename to "Kasi by yravg" (names people see only, owner's choice relayed 2026-11-15).** Island strings (tray/menu bar items, tooltips, About, Advanced Settings title, notices, permission and update messages, the Mac web window and app menu titles, the captions audio device name, the System page's own entry), `poni.rc` FileDescription/ProductName, the Mac `Info.plist` (CFBundleName/DisplayName "Kasi", `LSHasLocalizedDisplayName` + `en.lproj/InfoPlist.strings` written by `make_mac_app.sh`), DMG `Kasi-<v>-mac.dmg` volume "Kasi", Setup `Kasi-Setup-<v>.exe` (`.iss`: `AppName` Kasi, `AppLongName`, `AppKey` yravgSubMeetly for the Run value; `[InstallDelete]` removes the old Start menu entries), `make_update_feed.py`, both workflows' artifact paths, the app window (`app.html`/`minutes.html` wordmark "Kasi" + small muted "by yravg", titles, welcome, export footers, the About pane). Kept: bundle id, AppId, install folder, `yravgSubMeetly.exe`, `yravgSubMeetly.app` folder, data folders (`%APPDATA%`/`Application Support`/`Documents`/`Downloads` `yravgSubMeetly`), window classes, the Run value name, storage keys, native host, user agents, logs, repo. The updater accepts any plain file name in the version's release and the Mac install takes any `.app` in the DMG, so 1.4.5 copies update to the renamed files; the landing page matches assets by `.exe` / `-mac.dmg`. Not renamed: the Chrome extension (manifest name, context menu, in-page overlay brand, its i18n hints), `site/` (another session). Dry run on the Mac: `make_mac_app.sh` made `Kasi-1.4.6-mac.dmg`, bundle id unchanged, signature valid.

### Rename and the real-pill showcase (2026-11-15, later)

- **Renamed to Kasi by yravg** (owner's choice "Names users see"): the site, brand sheet, icon page and share image say Kasi; bundle ids, data folders, storage keys and the repo keep yravgSubMeetly. The app-side rename (window, tray, pill, About, installer and DMG names) was handed to the Kasi-in-app session.
- **Showcase = the app as it is.** `site/showcase/island.js` (+ `island.css`) is a replica of the pill drawn from the Rust code (`pill/*.rs`, `pages/*.rs`, `motion.rs`): Paper theme (white) by default, idle Clock/Kasi/Minimal, beats idle, captions, live, minutes, accept, inbox, media, today, fold; `site/showcase/desktop.js` (+ `desktop.css`) draws the Mac (notch, menu bar, Dock) and Windows 11 (taskbar, tray) screens with the pill where the app puts it (Mac: 40 pt from the top at the notch; Windows: top centre) and the subtitle overlay (bottom centre, 80 % width). Test pages: `site/showcase/island-test.html`, `desktop-test.html`.
- The hero shows a close-up of the top of the screen (pill near 1:1, macOS / Windows switch, beat chips); a new section "On your Mac. On your PC." shows the whole desktop with Meeting / Video / Menu and the subtitle window. The replica needs a unitless `--isl-scale` (main.js sets it from the desktop's `--dsk-pt`); a `px` value collapses its height to 0.

## Island 1.5.1: Refine on the Aa strip, repo guard, industry packs plan (2026-12-01)

- Installed on the laptop: **1.5.1** (`island/dist/Kasi-Setup-1.5.1.exe`, sha256 840ddeba…7cbf), built in `E:\cargo-target\wpagpu` (D: not mounted).
- Aa strip has a Refine switch; with six chips it falls back to compact labels ("Auto", "EN") when the pill is narrow. Not seen on screen.
- `.gitignore` + `test/no-recorded-data.test.mjs`: only demo media is tracked; anything recorded goes to `local/`.
- EPCI industry packs: run under mattpo; state in `docs/handoff/industry-packs.md`. Pushed to main as c24ddce.

## Island 1.5.2: overlay Aa, Minutes delete, caption autosave, Fast-mode Live line (2026-12-01)

- Installed on the laptop: **1.5.2** (`island/dist/Kasi-Setup-1.5.2.exe`, 40.8 MB), built from the uncommitted tree on `fix/caption-backlog` (other sessions' edits are in it too; nothing committed).
- Overlay (Windows): strip buttons `[EN → TH ▾] [Aa] [✕]`; Aa menu = `tray::overlay_look_items`; new `OverlaySettings` fields `face`, `bold`, `shadow`, `align`, `width_pct`, `translation_first`, `hide_after_s` (serde defaults keep the old look); Alt+Shift+O (`HOTKEY_OVERLAY`, registered only while captions run); Live tab "Overlay on/off" and "Autosave on/off" pills. Mac overlay reads only `width_pct`.
- Minutes: Delete -> Confirm delete / Keep in the record head; `DELETE /notes/<id>` via `HelperService::delete`.
- `Settings::autosave_captions` (default true): off, `end_session` drops the lines (Windows and Mac).
- Engine: `/translate?live=1` records the Live line (Fast latency used to leave the Live page on a stale line with no original); `collapse_repeats` (3+ repeats kept twice) on `/draft` sources and all translations; `clean_translation` drops model commentary ("Okay, let's see. The user's message…") and text before `</think>`.
- Build notes: E: was full (LNK1180); engine needs `LIBCLANG_PATH=E:/tools/libclang`, `VULKAN_SDK=E:\VulkanSDK`, and VS BuildTools cmake on PATH; ISCC needs `/DVulkanLoader=E:\cargo-target\wpagpu\vulkan-1.dll`.
- Not seen on screen: the new overlay buttons and menus (the strip was off in settings), hide-when-quiet timing.

## Island 1.6.0: ASEAN languages and 31 industry packs (2026-12-02)

- Installed on the laptop: **1.6.0** (`island/dist/Kasi-Setup-1.6.0.exe`, 39.0 MB, sha256 e179a1c3...7619). Built in `E:\cargo-target\wpagpu`.
- All ASEAN languages in every picker (Tetum translate-into only), 31 industry packs (Meeting field), speech prompt, live heard-as fix in the engine, term-aware translation, script check, language lock. Status, gates and next steps: `docs/handoff/asean-languages.md`; plan `docs/roadmap/asean-languages.md`.
- Workers: Antigravity `agy` with `gemini-4-neon-medium` (owner's choice, 2026-12-02), Orca run run_92a3cfbb384c.

## Island 1.6.1: ASEAN Wave 2 — A20 benchmark, A16 context MT, A14 Gemma 3 tier, A10 specialized ASR, A08 UI (2026-12-02)

- Installed on the laptop: **1.6.1** (`island/dist/Kasi-Setup-1.6.1.exe`, 38.8 MB, sha256 `c653cbc4...14a1`), built in `E:\cargo-target\wpagpu` after freeing `E:\cargo-target\sm-calendar*` (~23.5 GB; `E:` now ~24 GB free). Note: silent install needs `/FORCECLOSEAPPLICATIONS` alongside `/CLOSEAPPLICATIONS` so headless `submeetly-engine.exe` closes cleanly; launch via `explorer.exe` with the exe path quoted (username has spaces).
- Completed remaining ASEAN roadmap items:
  - **A20 (`scripts/bench-asean.py`, `test/bench-asean.test.mjs`)**: local MT (chrF++), code-switching (A09), context latency (A16), and FLEURS ASR (WER/CER) harness writing reports to `local/bench-asean/`. Baseline on `Qwen3-1.7B-GGUF`: mean 47.62 chrF++ (strong on `id/vi/th/ms` 55–76, weak on `km` 23.3 / `ta` 17.9 / `my` 15.3 / `lo` 6.0 / `tet` 5.1; all non-Latin script ratios 1.000).
  - **A16 (`translate.rs`, `engine.rs`, `app.rs`)**: bounded previous-line context (`Context (do not translate): …`, 80 chars fast / 160 chars accurate) wired through `/draft` and `/translate?prev=&field=`. Measured live on `Qwen3-1.7B-GGUF`: **+5.1%** p50 latency (967.5 → 1016.7 ms, PASS `<= +10%`).
  - **A14 (`translate.rs`, `models.rs`)**: native `quantized_gemma3` GGUF support (SentencePiece Unigram GGUF tokenizer + Gemma chat template) + catalog rows `bullerwins/translategemma-4b-it-GGUF` and `aisingapore/Gemma-SEA-LION-v4-4B-VL-GGUF`.
  - **A10 (`ggml.rs`, `whisper.rs`, `models.rs`)**: per-model GGML repo + `no_timestamps` flag, adding Pathumma Thai, Thonburian Thai, and PhoWhisper Vietnamese (`no_timestamps = true`) catalog rows.
  - **A08 (`src/lib/notes-api.js`, `src/minutes.js`, `dist/minutes.js`)**: Minutes "Apply correction" teaches the active pack via `POST /packs/heard`.
  - **A09 & packs**: restored `WHO`, `FAST`, `CAR`, `A*STAR`, `ASEAN` across 8 packs; A09 code-switching test kept 21/21 (100.0%) verbatim Latin jargon terms across `id, th, ms, tl, vi`.
- Gates: JS 80/80 pass; engine lib 221/224 pass (same 3 pre-existing Windows env failures in untouched files); `clippy -D warnings` 0 warnings; island release tests pass (669 `poni-core` + `poni` suites, 0 fail); live `/models` 22 rows, `/packs` 31 packs.
- Not run: downloading and live-benchmarking the 2.49 GB Gemma 3 GGUFs or 1.08–1.53 GB Thai/Vietnamese GGMLs against FLEURS/FLORES+ (`HF_TOKEN` needed for `flores_plus` with `tet_Latn`).
- Preserved untouched in working tree (from other sessions): `island/crates/poni/src/pill/quick_captions.rs`, `engine-rs/engine/packs/epci-offshore.csv`, `docs/handoff/worktree-cleanup-2026-12-02.md`.

