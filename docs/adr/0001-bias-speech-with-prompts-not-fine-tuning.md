# ADR 0001: Bias speech recognition with prompts and packs, not fine-tuning

- Status: proposed (2026-12-01)
- Spec: `docs/specs/industry-packs.md`

## Context

Live captions miss EPCI offshore jargon. The engine runs whisper large-v3-turbo (q5, whisper.cpp,
Vulkan on the RTX 4060) on 4-second windows with no vocabulary and no previous text. The owner
cannot share meeting recordings, so there is no labelled audio from real meetings.

## Alternatives

1. **Prompt biasing with industry packs**: vocabulary plus the last caption line as Whisper's initial
   prompt, and a heard-as fix after recognition. No training data. Works on any Whisper model.
2. **Fine-tune Whisper (LoRA) per industry**: needs hours of labelled field audio, a training run per
   model and update, and a converted ggml file per pack. Large downloads per field.
3. **Cloud keyterm features** (Deepgram, AssemblyAI): good accuracy, but audio leaves the computer,
   which breaks the product's on-device default.

## Decision

Alternative 1. Revisit alternative 2 only if the test set shows keyword recall still too low after the
prompt, the heard-as fix and the language lock.

## Why

Commercial meeting tools appear to bias at decode time with term lists rather than retrain per customer.
It needs no recordings, no extra model download, and every correction helps the next meeting at once.

## Consequences

- A prompt can make Whisper repeat prompt words in near-silence: a prompt-echo guard is required.
- Prompting is a soft bias; heavily accented or noisy speech can still be wrong.
- Packs are plain data anyone can review; they hold terms only, no recorded content.

## Replaces

Nothing. Today there is no domain adaptation in the live path.
