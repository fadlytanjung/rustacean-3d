---
trigger: glob
description: "Backend conventions for Rust full stack: Leptos + Axum + Bevy (WASM) on Cloud Run."
globs: crates/**/*.rs, Cargo.toml, crates/**/Cargo.toml
---
<!-- anycrew:generated from anycrew/rules — edit the source and run `anycrew sync` -->

# Backend conventions

- Rust stable, edition 2024, one Cargo workspace; `cargo fmt` and `cargo clippy -D warnings` clean.
- Crates: `app` (Leptos UI, shared SSR/hydrate), `server` (Axum main), `scenes` (Bevy), `quiz` (pure logic, no I/O), `content` (lesson loaders), `runner`, `stt`, `xtask`.
- Pure logic lives in crates with no I/O; Firestore, HTTP and GCP access sit behind traits in `server` adapters.
- Errors: `thiserror` in libraries, `anyhow` only in binaries and xtask; no `unwrap()` or `expect()` outside tests and `main` startup.
- Async on Tokio; no blocking calls on the runtime; CPU-heavy work goes to `spawn_blocking` or its own service.
- Logging with `tracing`; never log tokens, cookies or personal data.
- Tests next to the code (`#[cfg(test)]`), integration tests in `tests/`; property tests with `proptest` for quiz grading and FSRS scheduling.
- Learning mode: every agent diff ends with a short 'Rust you just met' note linking the Rust Book section for each new concept.
