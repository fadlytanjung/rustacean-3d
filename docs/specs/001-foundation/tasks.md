# Tasks 001 — Foundation and Bevy spike

**By hand** = the builder writes it (learning mode, constitution P10); the agent reviews and explains.

## Slice 1 — Workspace and hello page

- [x] **T001-01** **By hand** Create the Cargo workspace with `crates/app` and `crates/server`; read Book ch. 1 and ch. 14.3 (workspaces) first. (AC-001-1)
  - Deviation (2026-12-02): written by the agent at the builder's request, not by hand. P10 still holds: the branch does not merge until the builder can explain each file. `.cargo/config.toml` turned out not to be needed (docs/16 §2).
- [x] **T001-02** **TDD** `GET /health` returns 200 `ok`: test `server::tests::health_ok`, then the route in `crates/server/src/main.rs`. (AC-001-2)
  - Changed 2026-12-03: was `/healthz`, renamed because Cloud Run reserves it (spec change log).
- [x] **T001-03** **By hand** `App` component with a counter signal in `crates/app/src/lib.rs`. (AC-001-1)
  - Deviation (2026-12-02): written by the agent at the builder's request, as T001-01. Render test `app::tests::app_renders_title_and_counter_at_zero` covers the server-rendered text; the click is checked in the browser in T001-04.
- [x] **T001-04** Wire Leptos SSR into Axum with cargo-leptos metadata; log each request with `tracing` (method, path, status, latency; never the query string); verify hydration in the browser. (AC-001-1)
  - Evidence (2026-12-02, headless Chrome via Playwright, `cargo leptos serve`): with JavaScript off the
    button reads "Clicked 0 times"; after hydration, 3 clicks give "Clicked 3 times"; no console
    errors. Same result with the binary started directly and only `LEPTOS_SITE_ROOT` set.
    Request log lines show method, path, status and latency; a `?token=` query was not logged.

## Slice 2 — Cloud Run

- [x] **T001-05** Multi-stage `Dockerfile` (cargo-chef, distroless). (AC-001-3)
  - Evidence (2026-12-02, Docker 29.6.2, native arm64 build on the builder's Mac): image 64.1 MB, cold
    build about 8 min. Container on port 8080: `/healthz` gives `ok`; release WASM served (117,015 bytes);
    headless Chrome hydrates and the counter reaches 3 with no console errors; logs are plain text and a
    `?code=` query was not logged; runs as uid 65532 with no shell. The final build step recompiles only
    the workspace crates and the Leptos crates that read `LEPTOS_*` at compile time; other dependencies
    come from the cooked layer. Also pinned `rust-toolchain.toml` to 1.100.1 to match the image.
    The `linux/amd64` image for Cloud Run is built in T001-07.
- [x] **T001-06** Create the GCP project, Artifact Registry repo, and enable Cloud Run. Manual, recorded in `docs/16` §8. (AC-001-3)
  - Deviation (2026-12-03): builder chose the existing shared project `cloud-hack2skill` instead of a new one
    (ADR-005 amendment). APIs were already enabled; created the `rustacean` registry repo with a keep-5 cleanup rule.
- [x] **T001-07** `scripts/deploy-app.sh` with min 0, max 3, concurrency 80, 1 vCPU, 512 MiB; deploy and check. (AC-001-3, AC-001-4)
  - Evidence (2026-12-03): first deploy (image `app:63d8412`, Cloud Build 37 min 40 s) found two faults:
    `/healthz` is reserved by Cloud Run (renamed `/health`, spec change log) and the service-level max was
    Cloud Run's default 20 (now `--max 3` next to `--max-instances 3`). Redeploy of `app:2f2ae9a` (Cloud Build
    37 min 53 s on e2-standard-2): `scripts/check-app.sh` passed all checks, service and revision min 0 / max 3,
    concurrency 80, cpu 1, 512Mi, label `app=rustacean-3d`, `GET /health` = `ok`, `/` renders the app.
    URL https://rustacean-app-110491117045.asia-southeast1.run.app. The 0.09 s first request followed the
    deploy, so it was not a cold start; a cold-start latency is recorded with T001-13 (spec edge cases).

## Slice 3 — Bevy spike

- [x] **T001-08** **By hand** `crates/scenes` with a minimal Bevy app that draws one cube; read Book ch. 5 (structs) and the Bevy quick start first. (AC-001-5)
  - Deviation (2026-12-03): written by the agent at the builder's request, as T001-01 and T001-03; the builder
    explains it back before merge (P10). Done before T001-07 was ticked because slice 3 depends only on slice 1
    and the first deploy was still building.
  - Evidence (2026-12-03): `scenes::tests::cube_scene_spawns_one_crate_one_light_one_camera` (fails when a second
    crate is spawned); `cargo run -p scenes` opens a window on the Apple M4 GPU with no warnings or errors in 10 s.
    The camera uses `Tonemapping::AcesFitted` because the default needs lookup tables (`tonemapping_luts`) that
    add WASM size. A screenshot was not possible from the agent's terminal (no screen-recording permission).
- [x] **T001-09** Ownership move scene: two arms, one crate, Play tween, fade of `s1`. (AC-001-5)
  - Evidence (2026-12-03): `scenes::ownership::tests::test_ac001_5_crate_waits_on_s1_until_play` and
    `test_ac001_5_play_moves_crate_to_s2_and_fades_s1` with injected time (the fade test fails when `s1` stops
    fading); boundary and monotonic tests for `move_progress`. Native window runs with no warnings.
    Play is the Space key for now; the HTML Play button and the `s1`/`s2` labels come with the page (T001-12).
    Replaces the T001-08 cube scene: its one-crate check lives on in `scene_has_one_crate_and_two_arms`.
- [x] **T001-10** `cargo xtask build-scenes`: wasm-bindgen, wasm-opt -Oz, Brotli. (AC-001-6)
  - Evidence (2026-12-03): builds two modules, because Bevy's `webgpu` feature overrides `webgl2`. Brotli sizes:
    WebGL2 2,802,037 B, WebGPU 2,326,839 B (table in `docs/02` §Spikes); both pipelines in 5 min 12 s on the
    builder's Mac. Clippy is clean on the WASM build (`--target wasm32-unknown-unknown --features webgl2`).
    The pass/fail check against 8 MB is T001-11.
- [x] **T001-11** **TDD** `cargo xtask size-check` fails over 8 MB: test `xtask::size::over_budget_fails`. (AC-001-6)
  - Evidence (2026-12-03): tests in `xtask` `size::tests` written first and seen failing against a stub that always
    passed (3 failed for the right reason); then `check`. Boundary: 7,999,999 B passes, 8,000,000 B and 8,000,001 B
    fail ("under 8 MB" read strictly as decimal MB). End-to-end tests use sparse files. Real run: WebGL2
    2,802,037 B (35.0 %), WebGPU 2,326,839 B (29.1 %), exit 0.
- [x] **T001-12** Spike page `/spike/ownership` mounts the canvas from Leptos. (AC-001-5)
  - Change (2026-12-03): constitution P11 amended by the builder to allow one-line wasm-bindgen bindings;
    the page loads the scene module from Rust through `import_module` (docs/05 §2). A 25-line JS loader was
    written first and deleted before commit.
  - Evidence (2026-12-03): `app` `spike::tests::spike_page_renders_canvas_code_labels_and_play` and
    `server::tests::spike_route_serves_the_scene_page` (seen failing with the route removed). Throwaway
    Playwright check on `cargo leptos serve`, headless Chrome: page loads with Play disabled and "Loading the
    3D scene…"; default run says "Scene ready (webgpu)" and loads `/scenes/webgpu/`; with `navigator.gpu`
    hidden it says "Scene ready (webgl2)" and loads `/scenes/webgl2/`. In both, the screenshot before Play
    shows the crate on blue `s1`; 2.5 s after Play it is on green `s2` and `s1` is gone. Space on the focused
    canvas does the same. No console errors (the browser's own `/favicon.ico` 404 aside); hello page still
    hydrates. Scene `.wasm` served as `application/wasm` with `content-encoding: br`.
  - Found and fixed: `wasm-bindgen-cli-support` omits the default `.wasm` path unless told not to
    (`omit_default_module_path(false)` in xtask); without it `init()` failed.
- [x] **T001-13** Measure cold load and fps on the MacBook Air (WebGPU and WebGL2); record in `docs/02` §Spikes. (AC-001-7)
  - Change (2026-12-03): the ADR-003 decision moved to T001-17, after the visual pass (builder's decision).
  - Evidence (2026-12-03): live revision `rustacean-app-00003-ldc` (image `5fbced0`), Chrome 158, a new
    browser per run. Time to interactive (first drawn frame, Play enabled), median of 5: WebGPU 1,089 ms,
    WebGL2 926 ms, worst 1,251 ms; 60 fps idle and playing, also in a window at pixel ratio 2. Over 3 s only
    when throttled to 10 Mbit/s. Cold start after 20 min idle (new instance in the logs): HTML 436 ms, TTI 1,534 ms. Throwaway Playwright script; full table in `docs/02` §Spikes.
  - Found: the first two deploys of `bd3d652` failed after the one-hour registry token expired; deploys now
    build on `e2-highcpu-8` (43 min; docs/16 §2). The app bundle is served uncompressed (gap in docs/20).
- [x] **T001-15** Art direction for scenes in `docs/12` §7 (soft studio toy) and the `scene-design` skill pinned to Bevy 0.20.1. (AC-001-10)
  - Evidence (2026-12-03): `docs/12` §7 (idea, palette with WCAG contrast computed against the backdrop,
    shapes, material recipes, light rig, camera, post-processing, motion rules mapped to `EaseFunction`,
    WebGL2 feature table). Every Bevy name was checked in the 0.20.1 crate source: bloom has a WebGL2 path;
    SSAO, atmosphere and auto exposure need storage textures or compute, so they are not used;
    `KhronosPbrNeutral` tonemapping needs no lookup tables. Skill in `.agents/skills/scene-design/` with an
    identical copy in `.claude/skills/scene-design/`. Docs only: the look is proven by T001-16 and T001-17.
- [x] **T001-16** **TDD** Ownership scene rebuilt to the art direction: arms hand the crate over (anticipation, arc, overshoot, settle), `s1` becomes a grey ghost, light rig, HDR, bloom, fog, anti-aliasing; motion curves tested with injected time; AC-001-5 tests stay green. (AC-001-5, AC-001-10)
  - Change: the whole timeline is one pure function, `pose_at(elapsed)`, in beats (reach, crouch,
    arc, land, take, release); 20 tests in `scenes::ownership::tests`, AC-001-5 and AC-001-10 by name.
    Robot arms with a bent elbow and a level palm; the crate's straps take the owner's colour; the
    ghost is opaque light grey (see-through showed the joints inside each other). Light values tuned
    from rendered frames: the first values turned every colour pastel. `examples/storyboard.rs` saves
    the poster and one PNG per beat for review. `docs/12` §7 holds the final values.
  - Found in the browser check: WebGL2 draws one directional light and dropped the key (no shadows, a
    dark floor). The rim is now a point light; `scene_has_one_directional_light_for_webgl2` guards it.
  - Evidence (2026-12-03, builder's Mac, Chrome 158, local `cargo leptos serve`): `cargo xtask
    build-scenes` WebGL2 2,880,364 B, WebGPU 2,407,443 B Brotli (was 2,808,834 and 2,328,803; size check
    36.0 % and 30.1 % of the budget). Poster, flight, take and end screenshots on WebGPU and WebGL2 look
    the same; contrast in the poster on both: blue 6.32, green 5.08, value body 1.97 (straps carry its
    edge). 60 fps playing on both at pixel ratio 2, worst frame 17.7 ms, three plays each; no console
    errors or warnings. Clippy clean for `scenes` on wasm32 (`webgl2`, `webgpu`) and `app` with
    `hydrate`. The builder's approval of the screenshots (AC-001-10) is part of T001-17.
- [x] **T001-17** Re-measure locally on a release build (size, load time with Chrome network throttling at the speeds used in T001-13, fps, both renderers), screenshots for the builder, record in `docs/02` §Spikes; builder sets ADR-003. No deploy: spec 001 is deployed once it is complete locally (`docs/16` §5). (AC-001-6, AC-001-7, AC-001-8, AC-001-10)
  - Evidence (2026-12-03, release build of `ecd09a4` on the builder's Mac, Chrome 158, same script as
    T001-13): interactive in 884 ms (WebGPU) and 984 ms (WebGL2) at 150 Mbit/s, 1,656 and 1,872 ms at
    25 Mbit/s, 3,108 and 3,543 ms at 10 Mbit/s (medians of 3); within −130 to +106 ms of T001-13. 60 fps
    idle and playing on both renderers. Table in `docs/02` §Spikes. The builder approved the screenshots
    (`docs/assets/t001-16-ownership-*.png`, AC-001-10) and accepted ADR-003 (Bevy), AC-001-8.

## Slice 4 — CI

- [x] **T001-14** `.github/workflows/ci.yml`: fmt, clippy `-D warnings`, nextest, size check. (AC-001-9)
  - Progress (2026-12-03): workflow written, jobs `check` and `wasm` (docs/16 §3). `cargo clippy` for
    `x86_64-unknown-linux-gnu` first failed in `winit` ("The platform you're compiling for is not
    supported by winit"); with Bevy's `x11` feature on Linux the workspace passes (all but `xtask`,
    whose `wasm-opt` builds C++ for the target, so it cannot be cross-checked from the Mac). Every
    other command passes on the Mac.
  - Evidence (2026-12-03): the repository is public at `fadlytanjung/rustacean-3d` (builder's choice;
    history rewritten to the noreply address first, docs/16 §8). Pull request #1, run `47067534631`,
    first run with no cache: job `check` passed in 14 min 41 s (fmt, clippy, 30 tests passed); job
    `wasm` passed in 21 min 40 s (three wasm32 clippy runs; scene modules 2,878,548 B WebGL2 and
    2,404,598 B WebGPU with Brotli built on Linux, 36.0 % and 30.1 % of the budget). AC-001-9.

## Close

- [x] **T001-99** Update `docs/20-implementation-status.md` (name the suite that covers each AC).
  - Evidence (2026-12-03): docs/20 has one row per spec 001 component with its status and a table
    mapping AC-001-1 to AC-001-10 to the tests, scripts, measurements and decisions that cover them;
    every test named there exists in `cargo nextest list --workspace`. New gaps: no automated browser
    test, the deploy checks run outside CI, the measurement scripts are not in the repository.
