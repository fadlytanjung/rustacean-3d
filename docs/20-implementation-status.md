# 20 — Implementation status

> What is actually built. Updated in the **same commit** as any change that adds, completes or
> removes a component. Statuses: **Specified** → **In progress** → **Built** (tests green, suite
> named) → **Deployed** · **Partial** (built without a test that would catch a regression) ·
> **Cut** (deliberately dropped, with reason).

_Last updated: 2026-12-02 — T001-03 App component._

## Components

| Component | Spec | Status | Notes (tests, deviations) |
|---|---|---|---|
| Repository, docs skeleton, agent guide | — | Built | `anycrew init`, preset `rust-leptos-bevy` |
| Docs: constitution, 01–05, 09, 16, 19, ADR-001 to 010 | — | Built | From the SDD review doc, 2026-12-02 |
| Workspace, hello page, Cloud Run deploy, Bevy spike | 001 | In progress | T001-01 to T001-03 done: workspace; `GET /healthz` (`server::tests::healthz_ok`, AC-001-2); `App` hello page (`app::tests::app_renders_title_and_counter_at_zero`, AC-001-1 server-rendered part). |
| Content pipeline, lesson player, auth, quiz + progress, guardrails | 002–004, 006, 009 | Not specified | M1 |

## Gaps

- Templates, each with a status line naming its owner: 06 (`/crew-llm`), 12 (`/crew-design`, before
  003), 14 (`/crew-security`, before 006), 17 (no owner yet). Partly filled from spec 001: 10, 11, 13, 15.
- No automated layer check: imports are only checked in review (docs/13 §2).
- Coverage floors in docs/15 are not enforced: no coverage tool in the check command yet.
- No contract test: nothing checks the routes against `contracts/openapi.yaml`.
- Open question: plan 001 lists `tracing`, but no 001 task uses it. Decide whether T001-04 adds
  request logs before the first deploy (T001-07).
- Region and product name are open (`01` §9).
