# ADR-007 — Code runner: Playground first, own Cloud Run runner before other users

**Status:** Proposed · **Date:** 2026-12-02 · **Deciders:** Fadly

## Context
Code cells and exercises need real rustc. Learner code is untrusted (P4).

## Options considered
| Option | What it costs | What it gives |
|---|---|---|
| Rust Playground API | Shared public service, rate limits, no service promise | Zero setup |
| **Own `runner` on Cloud Run** (chosen for M2) | ~1.5 GB image, 5 to 10 s cold start | Isolated container, no roles, no egress, our limits |
| Precompiled outputs only | No editing | Free |

## Decision
Code runs go through the `CodeRunner` port. M1 uses the Playground adapter while the builder is the only user; the own `runner` service (spec 005) is required before anyone else is invited.

## Consequences
- Good: start immediately; isolation before exposure.
- Bad: two adapters to keep.

## How to revisit
If compile CPU cost dominates, cache builds of unchanged code by hash.
