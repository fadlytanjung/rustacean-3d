# 03 — Product requirements

> **Status:** Draft · **Owner:** Fadly · **Decision:** [`01`](01-brainstorm-and-decision.md)

## 1. Problem and outcome
Learning Rust from the Book is passive and the hardest ideas (ownership, borrowing, lifetimes,
traits, concurrency) are invisible. rustacean-3d turns each Book section into a short 3D scene with
narration and captions, an explanation, a runnable code cell and a quiz graded by real rustc. A
learner finishes a lesson in 10 to 20 minutes and can explain the idea, not just recall it.

## 2. Users
| Persona | Job | Trigger | Success moment |
|---|---|---|---|
| Builder (Fadly): senior engineer new to Rust | Learn Rust by building and using the platform | Starting the project | Explains a borrow-checker error without looking it up |
| Experienced developer new to Rust (up to 1,000) | Get productive in Rust fast | Starting a Rust job or project | Passes the chapter 4 quiz first try |

## 3. Journeys
### J1 — Learner: take a lesson
1. Sign in with GitHub; open the chapter map (one station per chapter).
2. Open a section; watch a 30 to 90 s scene with narration and synced captions; pause, scrub, rotate.
3. Read the explanation beside the scene; follow the link to the Book section.
4. Edit and run the example in the code cell; see real compiler output.
5. Take the quiz by click, typing or voice; see why each answer is right or wrong.

### J2 — Learner: review
1. Open the review queue; answer the questions due today (FSRS schedule).
2. Missed questions return sooner; known ones later.

### J3 — Builder: add a lesson
1. Write `lesson.toml`, `script.md`, `explain.md`, `quiz.toml`, `scene.rs` in `content/<chapter>/<section>/`.
2. Run `cargo xtask build-content`; it checks every code claim with rustc, renders narration and captions.
3. Open a pull request; CI fails if any claim is wrong.

## 4. Scope
### 4.1 P0 — proves the decision end to end
Chapter map, lessons for chapters 1 to 6, scenes, narration with captions, code cells, quizzes,
progress, GitHub sign-in, deploy to Cloud Run with cost caps.
### 4.2 P1 — usable daily
Review queue (FSRS), voice answers and commands, own code runner, chapters 7 to 13.
### 4.3 P2 — complete course
Chapters 14 to 21, AI tutor grounded on the lesson, scenes that react to code edits, free-text
answer feedback.

**Cut line:** If we only ship P0, the demo shows chapters 1 to 6 end to end for the builder.

## 5. Functional requirements
| ID | Requirement (one testable sentence) | Priority | Journey |
|---|---|---|---|
| FR-001 | The chapter map lists every Book chapter, and each lesson page links its Book section URL | P0 | J1 |
| FR-002 | A lesson plays a 3D scene with play, pause, scrub and free camera controls | P0 | J1 |
| FR-003 | Narration plays with captions highlighted word by word, at speeds 0.75x to 1.5x | P0 | J1 |
| FR-004 | A code cell compiles and runs the learner's edited code and shows rustc output in full | P0 | J1 |
| FR-005 | Quizzes support multiple choice, predict the output, does it compile, fix the error and short code exercises | P0 | J1 |
| FR-006 | Progress (lessons seen, best quiz score) is saved per signed-in user | P0 | J1 |
| FR-007 | A learner signs in with GitHub and signs out | P0 | J1 |
| FR-008 | Missed questions enter a review queue scheduled by FSRS | P1 | J2 |
| FR-009 | A learner can answer by voice, and say "repeat", "next", "explain again" | P1 | J1 |
| FR-010 | `cargo xtask build-content` fails when a code sample does not compile or fail as its lesson claims | P0 | J3 |
| FR-011 | An AI tutor answers questions grounded on the current lesson and its Book section | P2 | J1 |
| FR-012 | Some scenes react live to edits in the code cell | P2 | J1 |

## 6. Non-functional requirements
| ID | Requirement | Priority | How measured |
|---|---|---|---|
| NFR-001 | First lesson interactive in under 3 s; 3D payload under 8 MB compressed per lesson | P0 | Scripted cold-browser load on a MacBook Air, broadband: first scene frame drawn and Play enabled (`02` §Spikes); CI size check |
| NFR-002 | 60 fps on Apple silicon; 2D fallback when WebGPU and WebGL2 are both missing | P0 | Manual check per scene |
| NFR-003 | Usable without sound or 3D: captions, text walk-through, keyboard controls, reduced motion | P0 | Accessibility checklist per lesson |
| NFR-004 | Learner code runs only in the isolated runner: no roles, no egress, 10 s, memory and output limits | P0 | Security tests in spec 005 |
| NFR-005 | Every lesson credits and links its Book section (MIT / Apache-2.0) | P0 | Content validator |
| NFR-006 | One GCP project, one environment; about USD 5 to 15 a month at 1,000 users; refuses requests (HTTP 429) instead of scaling cost | P0 | Billing report; load test hits 429 at the cap |
| NFR-007 | Per-user limits: 60 code runs and 5 minutes of voice per day | P1 | Integration tests |

## 7. Success metrics
| Metric | Target | How measured |
|---|---|---|
| Chapters live after M1 | 1 to 6 | Status page |
| Lesson duration | 10 to 20 min | Progress timestamps |
| First-try quiz pass rate | 60% to 80% | Attempts in Firestore |
| Monthly GCP cost | under USD 15 | Billing |

## 8. Constitution check
| Principle | How the PRD respects it, or the conflict |
|---|---|
| P2 | Grading and scheduling are deterministic; AI tutor (FR-011) explains only |
| P4 | Learner code and voice are untrusted; isolated runner (NFR-004) |
| P6 | One GCP project and environment (NFR-006) |
| P9 | Caps and per-user limits (NFR-006, NFR-007) |
| P12 | Book credit (NFR-005) |

## 9. Open questions
- Product name (placeholder: rustacean-3d).
- ~~GCP region~~ Decided 2026-12-02: `asia-southeast1` (Singapore), see `05` §7.
- Reuse Brown University's mdbook-quiz question bank? Only if its licence clearly allows it.
