# 20 — Implementation status

> What is actually built. Updated in the **same commit** as any change that adds, completes or
> removes a component. Statuses: **Specified** → **In progress** → **Built** (tests green, suite
> named) → **Deployed** · **Partial** (built without a test that would catch a regression) ·
> **Cut** (deliberately dropped, with reason).

_Last updated: 2026-12-02 — T001-02 healthz._

## Components

| Component | Spec | Status | Notes (tests, deviations) |
|---|---|---|---|
| Repository, docs skeleton, agent guide | — | Built | `anycrew init`, preset `rust-leptos-bevy` |
| Docs: constitution, 01–05, 09, 16, 19, ADR-001 to 010 | — | Built | From the SDD review doc, 2026-12-02 |
| Workspace, hello page, Cloud Run deploy, Bevy spike | 001 | In progress | T001-01, T001-02 done: workspace `app` + `server`; `GET /healthz` covered by `server::tests::healthz_ok` (AC-001-2). |
| Content pipeline, lesson player, auth, quiz + progress, guardrails | 002–004, 006, 009 | Not specified | M1 |

## Gaps

- Docs 06, 10–15, 17 are still templates; filled by `/crew-design`, `/crew-security` and later specs.
- Region and product name are open (`01` §9).
