# ADR-004 — Narration: Kokoro TTS rendered at build time

**Status:** Proposed · **Date:** 2026-12-02 · **Deciders:** Fadly

## Context
Narration text is fixed per lesson, so audio can be rendered once per edit instead of per play. Cost must stay near zero.

## Options considered
| Option | What it costs | What it gives |
|---|---|---|
| **Kokoro-82M via ort, at build time** (chosen) | Fewer voices; needs forced alignment for word timings | Free, Apache-2.0, near-commercial quality, runs on a MacBook, Rust pipeline |
| piper-rs | More robotic | Fast, tiny |
| Cloud TTS (Google, ElevenLabs, OpenAI) | Paid per character; secrets in build | Best voices, word timestamps |
| Browser speechSynthesis | Quality differs per OS | Free, instant |

## Decision
`xtask build-content` renders each lesson's `script.md` with Kokoro to Opus plus a caption timing file, uploaded to Cloud Storage with hashed names.

## Consequences
- Good: zero runtime cost; deterministic output.
- Bad: a content edit needs a re-render; voice quality to be confirmed on 3 sample lessons.

## How to revisit
If the 3 sample lessons sound poor, switch to Google Cloud TTS at build time (cost per edit, not per play).
