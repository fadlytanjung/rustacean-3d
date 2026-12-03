# Spec 001 — Foundation and Bevy spike

| | |
|---|---|
| **Status** | Built, all tasks done locally (2026-12-03); deploy waits for the builder's go (`docs/16` §5) |
| **Priority** | P0 |
| **Owner** | Fadly |
| **Depends on** | — |
| **Requirements** | FR-002 (spike), NFR-001, NFR-002, NFR-006 |
| **Design** | `docs/05` §2, §4, §7, §10 · `docs/12` §7 · `docs/16` · ADR-002, ADR-003, ADR-005 |

## Summary
Stand up the Cargo workspace, a hello-world Leptos page served by Axum locally and on Cloud Run
with its caps, CI gates, and a Bevy WebAssembly spike of one ownership scene that decides ADR-003
on measured size, load time and visual quality.

## User stories

### US-001-1: Run the app locally
- **AC-001-1** Given a fresh clone with the setup command run, when the builder runs `cargo leptos watch`, then `http://localhost:3000/` shows "rustacean-3d" rendered on the server and hydrated (a counter button works).
- **AC-001-2** Given the server is running, when `GET /health` is called, then it returns 200 with body `ok`.

### US-001-2: Deploy to Cloud Run
- **AC-001-3** Given the image is built, when it is deployed to the chosen region, then the public URL serves the same page and `/health`.
- **AC-001-4** Given the deployed service, when its configuration is read, then min instances is 0, max instances is 3, concurrency is 80, 1 vCPU, 512 MiB.

### US-001-3: Bevy ownership scene spike (ADR-003)
- **AC-001-5** Given the spike page `/spike/ownership`, when it loads, then a 3D scene shows a crate held by arm `s1`, and pressing Play moves it to arm `s2` while `s1` fades to a grey ghost (`let s2 = s1;`: `s1` still exists but can no longer be used).
- **AC-001-6** Given a release build, when the size check runs, then the scene's `.wasm` (after wasm-opt -Oz and Brotli) is reported in bytes; pass if under 8 MB.
- **AC-001-7** Given a MacBook Air on broadband, when the spike page is opened cold, then time to interactive is measured and recorded; pass if under 3 s and the scene holds 60 fps.
- **AC-001-8** Given the measurements and the visual pass, when the spike ends, then `docs/02-research.md` records them and ADR-003 is set to Accepted (Bevy) or superseded (three.js).
- **AC-001-10** Given the art direction in `docs/12` §7, when the ownership scene plays on WebGPU and on WebGL2, then it uses the style's lighting, materials, post-processing and motion rules, AC-001-5 to AC-001-7 still pass, and the builder approves screenshots of the start, the hand-off and the end.

### US-001-4: CI gates
- **AC-001-9** Given a pull request, when CI runs, then fmt, clippy `-D warnings`, nextest and the WASM size check must all pass.

## Out of scope
Lessons, content pipeline, auth, Firestore, runner, stt (later specs). The spike scene is thrown
away or moved into `scenes` by spec 003.

## Edge cases
- Browser without WebGPU: the spike must also run on WebGL2; record both.
- Cold start on Cloud Run: record the first-request latency.

## Change log
| Date | Change | Why |
|---|---|---|
| 2026-12-02 | First draft from the SDD | Start docs-first |
| 2026-12-02 | T001-04 also adds request logs with `tracing` | The first deploy (T001-07) should not run without request logs; builder's decision |
| 2026-12-03 | Health check path `/healthz` → `/health` (AC-001-2, AC-001-3) | Cloud Run reserves some paths ending in `z`: on the first deploy `/healthz` returned Google's 404 page and never reached the container ([Cloud Run known issues](https://cloud.google.com/run/docs/issues)); builder's decision |
| 2026-12-03 | NFR-001 is checked by a scripted cold-browser load, not Lighthouse (AC-001-7) | Lighthouse 10 removed TTI from its score, and its TTI does not see when a canvas scene draws; the script times the first drawn frame and Play (`02` §Spikes) |
| 2026-12-03 | Visual pass before ADR-003 (AC-001-10, AC-001-8 reworded; T001-15 to T001-17) | The measured scene was too basic to judge Bevy's visual quality; builder's decision: stay on Bevy, add a visual pass in the soft studio toy style, then decide ADR-003 |
| 2026-12-03 | AC-001-5: `s1` fades to a grey ghost instead of vanishing (`05` §10 updated) | Closer to Rust: a moved-from variable is still declared, using it is a compile error; part of the art direction (`12` §7) |
| 2026-12-03 | T001-17 re-measures locally with network throttling, not on a fresh deploy; the spec is deployed once it is complete locally | Builder's decision: no deploy per task (`16` §5). AC-001-7 was measured on the deployed page in T001-13; the throttled runs depend on the download, which local throttling reproduces |
