# 01 — Brainstorm & decision

> **Status:** Draft for review · **Decision owner:** Fadly · **Review by:** before spec 001 starts
> Source: SDD review doc "SDD: Rustacean 3D" (2 Dec 2026).

## 1. Inputs

### 1.1 The trigger
A senior engineer with no Rust experience wants to learn Rust by building something real. Reading
[the Rust Book](https://doc.rust-lang.org/book/) page by page is slow and passive. The idea: turn
the Book into an interactive 3D course (animated scenes, narration, runnable code, quizzes) and
build that platform in Rust, with AI agents doing much of the typing.

### 1.2 How success is judged
| Criterion | Weight | What it means for the choice |
|---|---|---|
| Builder learns Rust | 0.35 | The stack must make the builder write idiomatic Rust across web, async, ECS and data |
| Learner understands, not memorises | 0.25 | Visual metaphors for ownership, borrowing, lifetimes; quizzes graded by real rustc |
| Low cost | 0.20 | At most 1,000 users, USD 5 to 15 a month, capped; availability not promised |
| Shippable in small slices | 0.20 | Chapters 1 to 6 live after milestone 1 |

### 1.3 Constraints
- Platform: Google Cloud only, one project, one environment (Cloud Run, Firestore, Cloud Storage).
- Team: one person plus AI agents (anycrew crew).
- Budget: capped; under load, refuse requests rather than scale cost.
- Content: Rust Book is MIT / Apache-2.0; adapt with credit, do not copy wholesale.

### 1.4 What we already know how to do
| Capability | Reusable here? |
|---|---|
| Senior full-stack engineering, GCP, Cloud Run | Yes: infra, CI, auth patterns |
| AI-agent workflow (anycrew) | Yes: the whole SDD lifecycle |
| Rust | No: this is the learning goal |
| 3D / game engines | No: learnt through Bevy (ADR-003 spike) |

## 2. Problem scan
| Area | Pain | Who has it | Cost today | Demoable with data we can get? |
|---|---|---|---|---|
| Ownership and borrowing | Abstract rules, learnt by fighting the compiler | Every Rust newcomer | Weeks of frustration | Yes: Book chapter 4 |
| Lifetimes and traits | Hard to picture | Intermediate learners | Many give up | Yes: chapter 10 |
| Passive reading | No feedback loop | Book readers | Low retention | Yes: quizzes + spaced repetition |

## 3. Options
| # | Option | Why it is different |
|---|---|---|
| A | Read the Book plus Rustlings exercises | No build; no visuals; no product |
| B | 2D interactive Book (like Brown's experimental Book with quizzes) | Proven, but already exists |
| C | 3D animated Book course with voice and quizzes, built in Rust | Visual metaphors for the hardest ideas; builder learns full-stack Rust while building |

## 4. Scoring
| Option | Builder learns (0.35) | Learner understands (0.25) | Low cost (0.20) | Slices (0.20) | Total |
|---|---|---|---|---|---|
| A | 2 | 2 | 5 | 5 | 3.2 |
| B | 3 | 3 | 4 | 4 | 3.4 |
| C | 5 | 4 | 4 | 3 | 4.15 |

## 5. Decision
Build **rustacean-3d** (placeholder name): a web course that turns each Rust Book section into a
short 3D scene with narration and captions, an explanation, a runnable code cell and a quiz graded
by real rustc, with spaced repetition for missed questions. It is for the builder first, then up to
1,000 learners. It is written in Rust (Leptos, Axum, Bevy) and runs on Cloud Run with Firestore. It
is not a replacement for the Book, not a social platform, and not a mobile app.

## 6. Out of scope and cut line
Out: leaderboards, forums, cohorts, native apps, non-English content, multiple environments.
Cut line: if only P0 ships, chapters 1 to 6 work end to end with scenes, narration, code cells and
quizzes, for the builder alone.

## 7. Risks and mitigations
| Risk | Likelihood | Impact | Mitigation | Owner |
|---|---|---|---|---|
| Bevy WASM too big or slow | Medium | High | Spike in spec 001; three.js fallback (ADR-003) | Fadly |
| Agents write everything; builder learns little | High | High | Learning mode (constitution P10) | Fadly |
| Scene authoring is slow | High | Medium | Fixed scene vocabulary (`docs/05` §10) | Fadly |
| Code-runner abuse | Medium once public | High | Separate runner service, no egress, limits (ADR-007) | Fadly |
| Cost overrun | Low | Medium | Caps and budget cutoff (ADR-005) | Fadly |

## 8. Name candidates
| Name | Collisions checked | Verdict |
|---|---|---|
| rustacean-3d | Not checked | Placeholder |

## 9. Open questions
| Question | Owner | Needed by |
|---|---|---|
| Final product name | Fadly | Before public launch |
| GCP region (Singapore asia-southeast1 or Jakarta asia-southeast2) | Fadly | Spec 001 deploy task |
