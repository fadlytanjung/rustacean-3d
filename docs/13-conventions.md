# 13 — Conventions

> How code is organised and written so that every feature looks like it was written by one person.
> Coding agents follow this page through `.agents/rules/`.

## 1. Repository layout
```
rustacean-3d/
├── AGENTS.md                  agent guide (read first)
├── docs/                      specs, ADRs, status
├── contracts/                 machine-readable contracts
├── crates/
├── crates/app/
└── .agents/                   rules, skills, agents (anycrew)
```
## 2. Layers and allowed imports
| Layer | May import | Must not |
|---|---|---|
Enforced by: <tool> in `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo nextest run --workspace`.
## 3. Patterns we use, and where
| Pattern | Where | Why |
|---|---|---|
| Ports & adapters | | swap external systems for fakes |
| Composition root | | no globals |
| Policy as configuration | | reviewable rules |
## 4. Language conventions
<!-- Filled from the preset; edit freely. -->
### Backend
- Rust stable, edition 2024, one Cargo workspace; `cargo fmt` and `cargo clippy -D warnings` clean.
- Crates: `app` (Leptos UI, shared SSR/hydrate), `server` (Axum main), `scenes` (Bevy), `quiz` (pure logic, no I/O), `content` (lesson loaders), `runner`, `stt`, `xtask`.
- Pure logic lives in crates with no I/O; Firestore, HTTP and GCP access sit behind traits in `server` adapters.
- Errors: `thiserror` in libraries, `anyhow` only in binaries and xtask; no `unwrap()` or `expect()` outside tests and `main` startup.
- Async on Tokio; no blocking calls on the runtime; CPU-heavy work goes to `spawn_blocking` or its own service.
- Logging with `tracing`; never log tokens, cookies or personal data.
- Tests next to the code (`#[cfg(test)]`), integration tests in `tests/`; property tests with `proptest` for quiz grading and FSRS scheduling.
- Learning mode: every agent diff ends with a short 'Rust you just met' note linking the Rust Book section for each new concept.

### Frontend
- Leptos 0.8 components with signals; no JS frameworks; JS only for the CodeMirror island.
- Bevy scenes are loaded per lesson and must stay under the WASM size budget in docs/05.
- Every scene has captions and a text walk-through; keyboard controls; respects prefers-reduced-motion.
## 5. Git conventions
- Branch per spec; commit `feat(NNN): …` with `Tasks:` and `AC:` trailers; one task per commit.
