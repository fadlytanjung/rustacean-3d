# Specs

Each folder is one feature, written spec-first: **`spec.md`** (what and why, with acceptance
criteria) → **`plan.md`** (how, which files) → **`tasks.md`** (ordered, test-first checklist).

## Index and build order

| # | Spec | Priority | Depends on | Status |
|---|---|---|---|---|
| [001](001-foundation/spec.md) | Foundation: workspace, Leptos + Axum on Cloud Run, Bevy spike | P0 | — | Built; deploy waits for the builder's go |
| 002 | Content pipeline: lesson format, `xtask build-content`, rustc checks, narration | P0 | 001 | Not written |
| 003 | Lesson player: chapter map, lesson page, scene loading, captions | P0 | 001, 002 | Not written |
| 006 | Auth: GitHub sign-in, encrypted cookie | P0 | 001 | Not written |
| 004 | Quiz engine and progress (Playground runner) | P0 | 002, 003, 006 | Not written |
| 009 | Cost guardrails: caps, rate limits, budget cutoff | P0 | 001, 004 | Not written |
| 005 | Own runner service | P1 | 004 | Not written |
| 007 | Review queue (FSRS) | P1 | 004 | Not written |
| 008 | Voice: stt service, voice answers and commands | P1 | 004 | Not written |

```mermaid
flowchart TB
  s001["001 foundation"] --> s002["002 content pipeline"]
  s001 --> s006["006 auth"]
  s002 --> s003["003 lesson player"]
  s001 --> s003
  s003 --> s004["004 quiz + progress"]
  s006 --> s004
  s004 --> s009["009 cost guardrails"]
  s004 --> s005["005 own runner"]
  s004 --> s007["007 review queue"]
  s004 --> s008["008 voice"]
```

## How a coding agent works a spec

1. Read `AGENTS.md`, then the spec's `spec.md`, `plan.md` and every doc they link.
2. Take the first unchecked task in `tasks.md`. For **TDD** tasks, write the failing test first.
   Tasks marked **By hand** are written by the builder; the agent reviews and explains.
3. Implement the smallest change that makes it pass; run `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo nextest run --workspace`.
4. Tick the task, commit `feat(NNN): …` with `Tasks: TNNN-nn` in the body.
5. If the spec is wrong or unclear, stop and propose a spec change. Do not silently diverge.
6. When the spec's tasks are done, update `docs/20-implementation-status.md`.

The `/crew-spec`, `/crew-implement` and `/crew-verify` skills encode this loop.
