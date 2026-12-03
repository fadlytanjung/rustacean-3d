# 13 — Conventions

> How code is organised and written so that every feature looks like it was written by one person.
> Coding agents follow this page through `.agents/rules/`.

## 1. Repository layout
```
rustacean-3d/
├── AGENTS.md                  agent guide (read first)
├── Cargo.toml                 workspace: members, edition, shared lints, cargo-leptos settings
├── Cargo.lock                 committed; pins every dependency
├── rust-toolchain.toml        pinned Rust version + wasm32 target
├── Dockerfile                 `app` image: cargo-chef, cargo-leptos, distroless (docs/16 §2)
├── .dockerignore              keeps docs, git and agent folders out of the image build
├── clippy.toml                lets tests use unwrap()/expect()
├── .cargo/config.toml         `cargo xtask` alias
├── contracts/
│   └── openapi.yaml           HTTP contract (authoritative, docs/10)
├── crates/
│   ├── app/                   Leptos UI (library)
│   ├── server/                Axum main (binary)
│   ├── scenes/                Bevy scenes (library + `cargo run -p scenes` viewer + browser entry)
│   └── xtask/                 `cargo xtask build-scenes` (scene WASM, wasm-opt, Brotli), `size-check`
├── docs/                      specs, ADRs, status
├── public/                    copied to the site root by cargo-leptos; `public/scenes/` is generated (git-ignored)
├── scripts/
│   ├── deploy-app.sh          build on Cloud Build, deploy, then run check-app.sh
│   └── check-app.sh           read the service back: caps, labels, /health and / (changes nothing)
└── .agents/                   rules, skills, agents (anycrew)
```
Crates `quiz`, `content`, `runner` and `stt` are added under `crates/` by the
spec that first needs them (docs/05 §9).

## 2. Layers and allowed imports
The layer table lives in [05 §4](05-architecture.md#4-boundaries-and-layers); this page does not
repeat it. Each crate is a layer.

Enforced by: Cargo. A crate can only `use` crates listed in its own `Cargo.toml`, so a forbidden
import shows up as a new line in that file and is checked in review (`/crew-review`). No automated
layer check runs in the check command yet (gap in docs/20).

## 3. Patterns we use, and where
| Pattern | Where | Why |
|---|---|---|
| Composition root | `crates/server/src/main.rs`: `main` builds the router and, later, wires adapters into ports | no globals |
| Router factory | `server::router()` returns the routes without binding a socket | route tests run in-process (docs/15 §1) |
| Ports & adapters | `server::ports` and `server::adapters` (05 §4); not built yet, first port `CodeRunner` in spec 004 | swap external systems for fakes |
| Policy as configuration | limits as environment variables (docs/16 §4); first used in spec 009 | reviewable rules |
| Motion as pure functions of time | `scenes::ownership` (`pose_at` returns everything that moves at one moment); Bevy systems only advance the clock and apply the pose; tests drive time with `TimeUpdateStrategy::ManualDuration` | animation tested without a real clock or a GPU (docs/12 §7.8) |

## 4. Language conventions
### Backend
- Rust stable, edition 2024, one Cargo workspace; `cargo fmt` and `cargo clippy -D warnings` clean.
- The Rust version is pinned in `rust-toolchain.toml` so local builds, CI and the image agree; a new
  Rust release cannot break the build with new lints. Bump it on purpose, together with
  `RUST_VERSION` in the `Dockerfile`.
- Crates: `app` (Leptos UI, shared SSR/hydrate), `server` (Axum main), `scenes` (Bevy), `quiz` (pure logic, no I/O), `content` (lesson loaders), `runner`, `stt`, `xtask`.
- Every crate inherits the workspace settings: `edition.workspace = true`, `publish.workspace = true` and `[lints] workspace = true`.
- Pure logic lives in crates with no I/O; Firestore, HTTP and GCP access sit behind traits in `server` adapters.
- Errors: `thiserror` in libraries, `anyhow` only in binaries and xtask; no `unwrap()` or `expect()` outside tests and `main` startup. Enforced by clippy `unwrap_used` and `expect_used` in `[workspace.lints.clippy]`; `clippy.toml` allows them in tests. `main` returns `Result` and uses `?` where it can; any other start-up `expect()` carries `#[expect(clippy::expect_used, reason = "…")]`.
- Async on Tokio; no blocking calls on the runtime; CPU-heavy work goes to `spawn_blocking` or its own service.
- Logging with `tracing`; never log tokens, cookies or personal data.
- Tests next to the code (`#[cfg(test)]`), integration tests in `tests/`; property tests with `proptest` for quiz grading and FSRS scheduling.
- Learning mode: every agent diff ends with a short 'Rust you just met' note linking the Rust Book section for each new concept.

### Frontend
- Leptos 0.8 components with signals; no JS frameworks; JS only for the CodeMirror island.
- Bevy scenes are loaded per lesson and must stay under the WASM size budget in docs/05.
- Every scene has captions and a text walk-through; keyboard controls; respects prefers-reduced-motion.

## 5. Git conventions
- Branch per spec (`spec/NNN-name`); commit `feat(NNN): …` with `Tasks:` and `AC:` trailers; one task per commit. Docs-only alignment commits use `docs(NNN): …`.
- A spec branch merges to `main` only when its gates are green and the builder can explain the diff (constitution P10).
