# ADR-008 — Speech-to-text: whisper-rs on its own Cloud Run service

**Status:** Proposed · **Date:** 2026-12-02 · **Deciders:** Fadly

## Context
Voice answers and commands are P1. Cost matters more than latency.

## Options considered
| Option | What it costs | What it gives |
|---|---|---|
| **whisper-rs (base model) on Cloud Run** (chosen) | 150 MB model, cold starts | Accurate on code words, private, mostly inside the free tier |
| Google Cloud Speech-to-Text v2 | Per-minute price becomes the largest cost line | No model to host |
| Browser SpeechRecognition | Firefox none; Chrome sends audio to Google | Free, live |

## Decision
`stt` service with whisper base, max 1 instance, 30 s clips, 5 minutes per user per day. Browser SpeechRecognition only for short commands where available.

## Consequences
- Good: cheapest at 1,000 users.
- Bad: a few seconds of cold start after idle.

## How to revisit
Switch to Google STT if accuracy or cold starts disappoint in the M2 spike.
