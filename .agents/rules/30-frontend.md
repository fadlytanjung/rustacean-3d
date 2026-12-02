---
trigger: glob
description: "Frontend conventions for Rust full stack: Leptos + Axum + Bevy (WASM) on Cloud Run."
globs: crates/app/**/*.rs, crates/scenes/**/*.rs, style/**
---
<!-- anycrew:generated from anycrew/rules — edit the source and run `anycrew sync` -->

# Frontend conventions

- Leptos 0.8 components with signals; no JS frameworks; JS only for the CodeMirror island.
- Bevy scenes are loaded per lesson and must stay under the WASM size budget in docs/05.
- Every scene has captions and a text walk-through; keyboard controls; respects prefers-reduced-motion.
