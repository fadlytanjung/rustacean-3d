# 19 — Delivery plan

## 1. Roles
| Role | Owns | Person |
|---|---|---|
| Product, architecture, approvals | PRD, ADRs, merges | Fadly |
| Implementation and review | Specs' tasks, reviews (anycrew crew) | AI agents, reviewed by Fadly |

## 2. Milestones
| Week (estimate) | Deliverable | Specs | Done when |
|---|---|---|---|
| 1–2 | M0 Spike: workspace, Cloud Run deploy, Bevy vs three.js decided | 001 | ADR-003 Accepted or superseded with numbers |
| 3–8 | M1 Foundations: chapters 1–6 live, quizzes, progress, sign-in, cost caps | 002, 003, 006, 004, 009 | Chapters 1–6 work end to end on Cloud Run |
| 9–14 | M2 Core Rust: chapters 7–13, review queue, voice, own runner | 005, 007, 008 | Own runner live; other users can be invited |
| 15–22 | M3 Advanced: chapters 14–21, AI tutor, reactive scenes, polish | later | Full Book covered |

What the builder learns per milestone: M0 cargo, crates, modules · M1 ownership, serde, async with
Axum · M2 traits, generics, errors, lifetimes · M3 threads, `Arc`, `Mutex`, async streams.

## 3. Cut line
P0 only: chapters 1 to 6 end to end for the builder (M1).

## 4. Definition of done (release)
- All P0 ACs have a passing test or a dated manual check in `docs/04`.
- Deployed to Cloud Run with caps verified; budget alerts set.
- `docs/20` reflects what is built.
