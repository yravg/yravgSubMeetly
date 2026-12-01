# Caption test set (public talks)

Owner decision 2026-12-01: no meeting recordings. The test set is built from public offshore
oil-and-gas talks, seminars, webinars and podcasts that cover the whole EPCI chain:
engineering, procurement, fabrication, transport and installation, hook-up and commissioning.

## Rules

- Everything downloaded stays in `local/test-set/` (git ignores it; `test/no-recorded-data.test.mjs`
  fails if any of it is tracked). Never commit audio, video, captions or transcripts from these sources.
- Prefer talks with captions uploaded by the creator. Automatic YouTube captions are not a reference.
- Download with the app's own yt-dlp path (audio only, no browser playback).
- Cut 30 to 90 second clips with dense field terms. Aim for 20 to 40 clips, mixed accents
  (Thai, Indonesian, Malaysian, Indian, British, American English).
- Correct each reference by hand for field terms, using the pack spellings.

## Layout (local only)

```
local/test-set/
  sources.csv          url, title, licence note, clip start, clip end
  clips/<id>.wav       16 kHz mono
  refs/<id>.txt        corrected reference text
  results/<date>.json  per clip: WER, keyword recall, latency, engine revision, field
```

## Measures

- Word error rate per clip and overall.
- Keyword recall: pack terms in the reference that appear correctly in the caption.
- Latency per window on this laptop (caption speed stays P0).

The first run, before any change, is the baseline. Every later step reports against it.
