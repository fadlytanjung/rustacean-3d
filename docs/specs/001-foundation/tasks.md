# Tasks 001 — Foundation and Bevy spike

**By hand** = the builder writes it (learning mode, constitution P10); the agent reviews and explains.

## Slice 1 — Workspace and hello page

- [x] **T001-01** **By hand** Create the Cargo workspace with `crates/app` and `crates/server`; read Book ch. 1 and ch. 14.3 (workspaces) first. (AC-001-1)
  - Deviation (2026-12-02): written by the agent at the builder's request, not by hand. P10 still holds: the branch does not merge until the builder can explain each file. `.cargo/config.toml` turned out not to be needed (docs/16 §2).
- [x] **T001-02** **TDD** `GET /healthz` returns 200 `ok`: test `server::tests::healthz_ok`, then the route in `crates/server/src/main.rs`. (AC-001-2)
- [x] **T001-03** **By hand** `App` component with a counter signal in `crates/app/src/lib.rs`. (AC-001-1)
  - Deviation (2026-12-02): written by the agent at the builder's request, as T001-01. Render test `app::tests::app_renders_title_and_counter_at_zero` covers the server-rendered text; the click is checked in the browser in T001-04.
- [x] **T001-04** Wire Leptos SSR into Axum with cargo-leptos metadata; log each request with `tracing` (method, path, status, latency; never the query string); verify hydration in the browser. (AC-001-1)
  - Evidence (2026-12-02, headless Chrome via Playwright, `cargo leptos serve`): with JavaScript off the
    button reads "Clicked 0 times"; after hydration, 3 clicks give "Clicked 3 times"; no console
    errors. Same result with the binary started directly and only `LEPTOS_SITE_ROOT` set.
    Request log lines show method, path, status and latency; a `?token=` query was not logged.

## Slice 2 — Cloud Run

- [ ] **T001-05** Multi-stage `Dockerfile` (cargo-chef, distroless). (AC-001-3)
- [ ] **T001-06** Create the GCP project, Artifact Registry repo, and enable Cloud Run. Manual, recorded in `docs/16` §8. (AC-001-3)
- [ ] **T001-07** `scripts/deploy-app.sh` with min 0, max 3, concurrency 80, 1 vCPU, 512 MiB; deploy and check. (AC-001-3, AC-001-4)

## Slice 3 — Bevy spike

- [ ] **T001-08** **By hand** `crates/scenes` with a minimal Bevy app that draws one cube; read Book ch. 5 (structs) and the Bevy quick start first. (AC-001-5)
- [ ] **T001-09** Ownership move scene: two arms, one crate, Play tween, fade of `s1`. (AC-001-5)
- [ ] **T001-10** `cargo xtask build-scenes`: wasm-bindgen, wasm-opt -Oz, Brotli. (AC-001-6)
- [ ] **T001-11** **TDD** `cargo xtask size-check` fails over 8 MB: test `xtask::size::over_budget_fails`. (AC-001-6)
- [ ] **T001-12** Spike page `/spike/ownership` mounts the canvas from Leptos. (AC-001-5)
- [ ] **T001-13** Measure cold load and fps on the MacBook Air (WebGPU and WebGL2); record in `docs/02` §Spikes; update ADR-003. (AC-001-7, AC-001-8)

## Slice 4 — CI

- [ ] **T001-14** `.github/workflows/ci.yml`: fmt, clippy `-D warnings`, nextest, size check. (AC-001-9)

## Close

- [ ] **T001-99** Update `docs/20-implementation-status.md` (name the suite that covers each AC).
