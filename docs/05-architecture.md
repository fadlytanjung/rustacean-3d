# 05 — Architecture

> Containers, flows and boundaries. Decisions that are expensive to reverse are in [`adr/`](adr/README.md).

## 1. Context
```mermaid
flowchart LR
  learner["Learner (browser)"] --> app["rustacean-3d on Cloud Run"]
  app --> fs[("Firestore")]
  app --> gh["GitHub OAuth"]
  learner --> gcs["Cloud Storage (assets)"]
  build["cargo xtask build-content"] --> gcs
```

## 2. Containers
| Container | Responsibility | Runs where | Talks to |
|---|---|---|---|
| `app` (crates `server` + `app`) | Leptos SSR and hydration, server functions, quiz grading, progress, auth | Cloud Run, 1 vCPU, 512 MiB, min 0, max 3, concurrency 80 | Firestore, GitHub, `runner` |
| Browser bundle: Leptos UI | Lesson pages, chapter map, quiz UI | Browser (WASM) | `app` |
| Browser bundle: Bevy scenes (`scenes`) | 3D scene per lesson, timeline keyed to narration cues | Browser (WASM, WebGPU / WebGL2) | Cloud Storage |
| CodeMirror 6 island (JS) | Code editor in lessons | Browser | Leptos via a thin JS binding |
| `runner` | Compile and run learner code in a temp dir with limits | Cloud Run, 2 vCPU, 2 GiB, min 0, max 2, concurrency 2, no roles, no egress | none |
| `stt` | Speech-to-text with whisper-rs (base model) | Cloud Run, 2 vCPU, 2 GiB, min 0, max 1, concurrency 2 | none |
| Firestore | Users, progress, review cards, attempts | GCP, Native mode, one region | — |
| Cloud Storage bucket | Narration (Opus), caption timings, scene WASM, lesson manifests | GCP, public, immutable hashed names | — |
| `xtask` | Build content: rustc checks, TTS (Kokoro via ort), caption alignment, upload | Builder's Mac and CI | Cloud Storage |

JavaScript dependencies (constitution P11): CodeMirror 6 only. ADR-003 accepted Bevy on
2026-12-03, so three.js is not used.

One-line JS bindings (constitution P11):

| Binding | Where | Why Rust cannot do it |
|---|---|---|
| `import_module(url)`: `return import(url)` | `crates/app/src/spike.rs` | Dynamic `import()` is JavaScript syntax, not a function; it loads a scene module chosen at runtime |

Scene modules during the spike (spec 001): `cargo xtask build-scenes` writes them to
`public/scenes/<webgpu|webgl2>/` (ignored by git), cargo-leptos copies `public/` to the site root,
and the `app` service serves them with Brotli. The `app` image builds them itself (T001-13). They move to the Cloud Storage bucket with the content
pipeline (spec 003).

## 3. Critical flows

### 3.1 Open a lesson
```mermaid
sequenceDiagram
  participant B as Browser
  participant A as app (Cloud Run)
  participant S as Cloud Storage
  participant F as Firestore
  B->>A: GET /learn/ch04/04-02
  A->>F: read progress (user)
  A-->>B: SSR HTML + hydrate WASM
  B->>S: GET manifest, narration .opus, captions, scene .wasm
  B->>B: play scene synced to narration cues
```

### 3.2 Run code / answer a quiz
```mermaid
sequenceDiagram
  participant B as Browser
  participant A as app
  participant R as runner
  participant F as Firestore
  B->>A: server fn run_code(lesson, code)
  A->>A: rate limit (60/user/day)
  A->>R: POST /run (code, limits)
  R-->>A: stdout, stderr, exit, timings
  A-->>B: result
  B->>A: server fn submit_answer(q, answer)
  A->>A: quiz::grade (pure)
  A->>F: write attempt, update FSRS card, progress
  A-->>B: correct?, explanation
```

## 4. Boundaries and layers
| Layer | May import | Must not |
|---|---|---|
| `quiz` (domain) | std, serde | any I/O, async runtime, Firestore, HTTP |
| `content` (domain + loaders) | `quiz`, serde, toml | Firestore, HTTP |
| `app` (UI) | leptos, `quiz` types | Firestore, GCP crates (server-only code behind `#[cfg(feature = "ssr")]`) |
| `server` (adapters + main) | everything above, axum, firestore, oauth2 | domain logic (it calls `quiz`) |
| `scenes` | bevy | `server`, Firestore |
| `runner`, `stt` | axum, tokio, whisper-rs (stt) | Firestore, user data |

Ports live in `server::ports` (traits: `ProgressStore`, `CodeRunner`, `SpeechToText`, `Clock`);
adapters in `server::adapters` (Firestore, HTTP runner, Playground runner, fakes for tests).

## 5. State, jobs and idempotency
- The app is stateless; sessions are an encrypted cookie (ADR-009).
- `submit_answer` carries a client-generated attempt id; the Firestore write uses it as the
  document id, so a retry does not double-count.
- No background jobs in v1. FSRS due dates are computed on read.

## 6. Limits and quotas
| Limit | Value | Enforced where |
|---|---|---|
| `app` max instances × concurrency | 3 × 80 | Cloud Run |
| `runner` max instances × concurrency | 2 × 2 | Cloud Run |
| `stt` max instances × concurrency | 1 × 2 | Cloud Run |
| Code runs per user per day | 60 | `server` rate limiter (Firestore counter) |
| Voice audio per user per day | 5 min | `server` |
| Requests per IP | 10/s burst 30 | tower-governor in `server` |
| Run time / memory / output | 10 s / 512 MiB / 64 KiB | `runner` |
| Voice clip length | 30 s | browser and `stt` |
| 3D payload per lesson | 8 MB compressed | CI size check |
| Budget cutoff | USD 30/month: `runner` and `stt` ingress set to internal | Budget → Pub/Sub → function (ADR-005) |

## 7. Regions, residency and environments
One GCP project, one environment (production), one region for Cloud Run, Firestore and the bucket.
Project: the existing, shared `cloud-hack2skill` (builder's decision, 2026-12-03; ADR-005 amendment).
Region: `asia-southeast1` (Singapore), decided by the builder on 2026-12-02. It is configuration
(`REGION`, docs/16 §4), never a literal in code. Previews are Cloud Run revisions
deployed with `--tag pr-N --no-traffic`.

## 8. Constitution check
| Principle | How the design satisfies it |
|---|---|
| P2 | Grading and FSRS in pure `quiz` crate |
| P4 | Learner code only in `runner` (no roles, no egress); voice audio only in `stt` |
| P6 | Cloud Run + Firestore + Cloud Storage, one project, one environment |
| P9 | Max instances, per-user limits, budget cutoff (§6) |
| P11 | JS limited to CodeMirror (§2) |

## 9. Specs to write, in build order
| # | Spec | Depends on |
|---|---|---|
| 001 | Foundation: workspace, hello Leptos + Axum on Cloud Run, Bevy spike (ADR-003) | — |
| 002 | Content pipeline: lesson format, `xtask build-content`, rustc checks, narration | 001 |
| 003 | Lesson player: chapter map, lesson page, scene loading, captions, controls | 001, 002 |
| 006 | Auth: GitHub sign-in, encrypted cookie | 001 |
| 004 | Quiz engine and progress (Playground runner behind `CodeRunner`) | 002, 003, 006 |
| 009 | Cost guardrails: caps, rate limits, budget cutoff | 001, 004 |
| 005 | Own runner service | 004 |
| 007 | Review queue (FSRS) | 004 |
| 008 | Voice: stt service, voice answers and commands | 004 |

## 10. Scene vocabulary
| Rust idea | 3D metaphor |
|---|---|
| Value and owner | A crate (box) held by a named robot arm |
| Move | The crate travels to a new arm; the old arm fades to a grey ghost: it is still in scope but can no longer be used (`12` §7) |
| Shared borrow `&T` | Glass beams to the crate; many allowed |
| Mutable borrow `&mut T` | One solid beam; a second beam turns red and the compiler error appears |
| Lifetime | A coloured floor zone; a reference cannot leave its zone |
| Stack and heap | Two floors: stack shelf and heap warehouse, pointers between |
| Trait | A socket shape; implementing types snap in |
| Threads, `Arc`, `Mutex` | Parallel conveyor lines sharing a locked crate |
