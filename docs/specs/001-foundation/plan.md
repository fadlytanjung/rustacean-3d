# Plan 001 — Foundation and Bevy spike

## Approach
Thinnest vertical slice first: a page that renders on the server, hydrates, and is live on Cloud
Run. Then the spike, which is the biggest risk in the project.

## Slice 1 — Workspace and hello page (proves: toolchain and Leptos SSR work)
| # | Change | File(s) | Depends on |
|---|---|---|---|
| 1 | Cargo workspace, edition 2024, shared lints | `Cargo.toml`, `rust-toolchain.toml`, `clippy.toml` | — |
| 2 | `app` crate: `App` component with a counter | `crates/app/src/lib.rs` | 1 |
| 3 | `server` crate: Axum main, Leptos routes, `/health`, request logs with `tracing` | `crates/server/src/main.rs` | 2 |
| 4 | cargo-leptos metadata | `Cargo.toml` `[[workspace.metadata.leptos]]` | 2, 3 |
**Done when:** AC-001-1 and AC-001-2 pass locally.

## Slice 2 — Cloud Run (proves: deploy path and caps)
| # | Change | File(s) | Depends on |
|---|---|---|---|
| 5 | Multi-stage Dockerfile with cargo-chef, distroless runtime | `Dockerfile` | slice 1 |
| 6 | Deploy script with caps from `docs/16` §5: builds the amd64 image on Cloud Build, deploys, then checks the caps and `/health` | `scripts/deploy-app.sh` | 5 |
**Done when:** AC-001-3 and AC-001-4 pass.

## Slice 3 — Bevy spike (proves: ADR-003)
| # | Change | File(s) | Depends on |
|---|---|---|---|
| 7 | `scenes` crate with minimal Bevy features: native set in T001-08 (`std`, `async_executor`, `multi_threaded`, `bevy_log`, `bevy_asset`, `bevy_window`, `bevy_winit`, `bevy_render`, `bevy_core_pipeline`, `bevy_pbr`, `bevy_mesh`, `bevy_camera`, `bevy_light`, `bevy_color`); `webgl2`/`webgpu` added for the WASM build (T001-10), `bevy_text` when a scene needs labels | `crates/scenes/` | 1 |
| 8 | Ownership move scene: two arms, one crate, Play button, tween | `crates/scenes/src/ownership.rs` | 7 |
| 9 | Build to WASM with wasm-bindgen; wasm-opt -Oz; Brotli, once per renderer (`webgl2`, `webgpu` features on `scenes`; Bevy cannot combine them) with the size-first `wasm-release` profile | `crates/xtask/src/scenes.rs`, `crates/scenes/src/web.rs`, `.cargo/config.toml` (alias) | 8 |
| 10 | Spike page mounts the canvas from Leptos: router with `/` and `/spike/ownership`; after hydration, Rust picks the renderer, imports the scene module through the one-line `import_module` binding (constitution P11, amended) and wires Play to the module's exported `play()` | `crates/app/src/lib.rs`, `crates/app/src/spike.rs`, `crates/scenes/src/web.rs`, `public/scenes/` (generated) | 2, 9 |
| 11 | Size check reports bytes and fails over budget | `xtask` `size-check` | 9 |
| 12 | Image builds the scene modules (`build-scenes`, then `size-check`, before `cargo leptos build`) so the deployed spike page can be measured; `check-app.sh` checks both modules are served (builder's choice, 2026-12-03) | `Dockerfile`, `.dockerignore`, `scripts/check-app.sh` | 10, 11 |
| 13 | Art direction for every scene, style "soft studio toy" (builder's choice, 2026-12-03): palette, materials, light rig, camera, post-processing, motion rules named after Bevy's easing curves, what works on WebGL2, size cost per feature; a project skill `scene-design` pinned to Bevy 0.20.1 that applies it | `docs/12-design-system.md` §7, `.agents/skills/scene-design/`, `.claude/skills/scene-design/` | 12 |
| 14 | Ownership scene rebuilt to the art direction: arms built from primitives that hand the crate over, `s1` left as a grey ghost, light rig, HDR, bloom, fog, anti-aliasing; motion curves are pure functions tested with injected time | `crates/scenes/src/ownership.rs`, `crates/scenes/Cargo.toml` | 13 |
| 15 | Re-measure locally on a release build (size, throttled load time, fps, both renderers), screenshots for the builder, ADR-003 decided; the deploy waits for the end of the spec (`docs/16` §5) | `docs/02-research.md`, `docs/adr/ADR-003-3d-engine.md` | 14 |
**Done when:** AC-001-5 to AC-001-8 and AC-001-10 recorded.

## Slice 4 — CI (proves: gates)
| # | Change | File(s) | Depends on |
|---|---|---|---|
| 16 | GitHub Actions: fmt, clippy, nextest, size check; also clippy for the browser builds; Bevy's `x11` feature on Linux so `winit` compiles there | `.github/workflows/ci.yml`, `crates/scenes/Cargo.toml` | slices 1, 3 |
**Done when:** AC-001-9 passes on a pull request.

## Contract and data changes
- `GET /health` is added to `contracts/openapi.yaml` (docs/10). No data changes.

## Dependencies
| Package | Version | Why |
|---|---|---|
| leptos, leptos_axum, leptos_router | 0.8 | UI and SSR (ADR-002) |
| axum | 0.8 | HTTP server |
| tokio | 1 | Async runtime |
| tower (dev only, feature `util`) | 0.5 | Route tests call the router with `oneshot`, no socket |
| bevy | 0.20 (0.20.1 locked), `default-features = false`, features as in slice 3 row 7; row 14 added `bevy_curve` (easing curves) and `bevy_post_process` (bloom), size cost recorded in `docs/12` §7.9; `bevy_anti_alias` and `tonemapping_luts` not added. Dev only: feature `png` for the storyboard example (`examples/storyboard.rs` saves review frames); it never reaches the scene modules | Spike (ADR-003) |
| wasm-bindgen | 0.2 (cargo-leptos uses the version in `Cargo.lock`) | WASM glue |
| tracing, tracing-subscriber (feature `env-filter`) | 0.1, 0.3 | Logs to stdout, level from `RUST_LOG` |
| tower-http (feature `trace`) | 0.6 | One log line per request (`TraceLayer`) |
| console_error_panic_hook | 0.1 | Readable Rust panics in the browser console (hydrate only) |
| app: leptos_router | 0.8 (0.8.17 locked) | Routes `/` and `/spike/ownership` |
| app (hydrate only): js-sys, wasm-bindgen-futures | 0.3, 0.4 (already in `Cargo.lock` through Leptos) | Renderer check and scene start from Rust |
| xtask: anyhow, brotli | 1, 9 | Errors in the task runner; Brotli compression in pure Rust |
| xtask: wasm-bindgen-cli-support | `=0.2.130` (must equal the `wasm-bindgen` in `Cargo.lock`; bump both together) | JS glue for the scene module, no separate CLI to install |
| xtask: wasm-opt | 0.133 (builds binaryen from C++, about 1.5 min the first time) | `-Oz` without installing binaryen |
| Build tools in the image: cargo-chef, cargo-leptos | 0.1.78, 0.3.13 (pinned in `Dockerfile`) | Dependency caching; the Leptos build |
| Base images: `rust:1.100.1-trixie`, `gcr.io/distroless/cc-debian13:nonroot` | pinned tags | Build stage; runtime with no shell, not root |
| bevy feature `x11`, Linux only (adds `x11-dl`, `x11rb`, `x11rb-protocol`, `gethostname`, `as-raw-xcb-connection`) | with bevy 0.20.1 | `winit` does not compile on Linux without a display protocol; CI runs on Linux. X11 is loaded at run time, so no system packages are needed |
| CI actions: `actions/checkout`, `Swatinem/rust-cache`, `taiki-e/install-action` (installs `cargo-nextest` 0.9.152) | v7.0.1, v2.9.3, v2.90.12, pinned by commit in `ci.yml` | Checkout, build cache, test runner without building it |

## Constitution check
| Principle | ✔ / conflict and how resolved |
|---|---|
| P1 | ✔ every task traces to an AC |
| P6 | ✔ Cloud Run only, one environment |
| P9 | ✔ caps in the deploy script |
| P10 | ✔ first Rust tasks are By hand |
| P11 | Conflict in T001-12 (loading a scene module needs `import()`); resolved by the builder's amendment: one-line wasm-bindgen bindings, listed in docs/05 §2 |

## Risks and open questions
- ~~Region~~ Decided 2026-12-02: `asia-southeast1` (docs/05 §7).
- Bevy minimal feature set may need tuning to hit the size budget.
- Visual pass (rows 13 to 15): effects that need compute shaders (SSAO, atmosphere, auto exposure) do not run on WebGL2, so the style must look right without them.
