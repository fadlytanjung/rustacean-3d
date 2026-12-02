# Spec 001 — Foundation and Bevy spike

| | |
|---|---|
| **Status** | Ready for review |
| **Priority** | P0 |
| **Owner** | Fadly |
| **Depends on** | — |
| **Requirements** | FR-002 (spike), NFR-001, NFR-002, NFR-006 |
| **Design** | `docs/05` §2, §4, §7 · `docs/16` · ADR-002, ADR-003, ADR-005 |

## Summary
Stand up the Cargo workspace, a hello-world Leptos page served by Axum locally and on Cloud Run
with its caps, CI gates, and a Bevy WebAssembly spike of one ownership scene that decides ADR-003
on measured size and load time.

## User stories

### US-001-1: Run the app locally
- **AC-001-1** Given a fresh clone with the setup command run, when the builder runs `cargo leptos watch`, then `http://localhost:3000/` shows "rustacean-3d" rendered on the server and hydrated (a counter button works).
- **AC-001-2** Given the server is running, when `GET /health` is called, then it returns 200 with body `ok`.

### US-001-2: Deploy to Cloud Run
- **AC-001-3** Given the image is built, when it is deployed to the chosen region, then the public URL serves the same page and `/health`.
- **AC-001-4** Given the deployed service, when its configuration is read, then min instances is 0, max instances is 3, concurrency is 80, 1 vCPU, 512 MiB.

### US-001-3: Bevy ownership scene spike (ADR-003)
- **AC-001-5** Given the spike page `/spike/ownership`, when it loads, then a 3D scene shows a crate held by arm `s1`, and pressing Play moves it to arm `s2` while `s1` fades out (`let s2 = s1;`).
- **AC-001-6** Given a release build, when the size check runs, then the scene's `.wasm` (after wasm-opt -Oz and Brotli) is reported in bytes; pass if under 8 MB.
- **AC-001-7** Given a MacBook Air on broadband, when the spike page is opened cold, then time to interactive is measured and recorded; pass if under 3 s and the scene holds 60 fps.
- **AC-001-8** Given the measurements, when the spike ends, then `docs/02-research.md` records them and ADR-003 is set to Accepted (Bevy) or superseded (three.js).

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
