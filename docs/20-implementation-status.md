# 20 — Implementation status

> What is actually built. Updated in the **same commit** as any change that adds, completes or
> removes a component. Statuses: **Specified** → **In progress** → **Built** (tests green, suite
> named) → **Deployed** · **Partial** (built without a test that would catch a regression) ·
> **Cut** (deliberately dropped, with reason).

_Last updated: 2026-12-03 — T001-99: spec 001 done locally; each AC mapped to its suite._

## Components

| Component | Spec | Status | Notes (tests, deviations) |
|---|---|---|---|
| Repository, docs skeleton, agent guide | — | Built | `anycrew init`, preset `rust-leptos-bevy` |
| Docs: constitution, 01–05, 09, 16, 19, ADR-001 to 010 | — | Built | From the SDD review doc, 2026-12-02 |
| Workspace, hello page `/`, `/health`, request logs (`app`, `server`) | 001 | Deployed | Cloud Run `rustacean-app`, `asia-southeast1`, revision `rustacean-app-00003-ldc` (T001-07, T001-13). Tests: `app::tests`, `server::tests`. |
| Container image and deploy scripts | 001 | Deployed | `Dockerfile` (cargo-chef, distroless, builds the scene modules), `scripts/deploy-app.sh` (Cloud Build on `e2-highcpu-8`), `scripts/check-app.sh` (caps, `/health`, both scene modules). Used for every deploy since T001-07. |
| Ownership scene (`scenes`) | 001 | Built | Rebuilt to the art direction (docs/12 §7) in T001-16; `scenes::ownership::tests`, 20 tests. 2.41 MB WebGPU and 2.88 MB WebGL2 with Brotli. The deployed revision still runs the T001-13 scene. |
| Spike page `/spike/ownership` | 001 | Deployed (T001-13 scene) | Starts the scene from Rust on WebGPU or WebGL2. Tests: `app::spike::tests`, `server::tests::spike_route_serves_the_scene_page`; the scene in the browser by recorded checks (T001-12, T001-16). Its text for the rebuilt scene is Built, not deployed. |
| Scene build and size budget (`xtask`) | 001 | Built | `cargo xtask build-scenes`, `cargo xtask size-check`; `xtask` `size::tests`, 5 tests. Runs in the image build and in CI job `wasm`. |
| CI (`.github/workflows/ci.yml`) | 001 | Built | Jobs `check` and `wasm` on every pull request (docs/16 §3); passed on pull request #1, run `47067534631`. Repository public at `fadlytanjung/rustacean-3d`. |
| Content pipeline, lesson player, auth, quiz + progress, guardrails | 002–004, 006, 009 | Not specified | M1 |

## Spec 001: acceptance criteria and what covers them

All tasks of spec 001 are done locally (T001-99, 2026-12-03). The changes since T001-13 reach Cloud
Run with the spec's deploy, which waits for the builder's go (docs/16 §5).

| AC | Covered by | Kind |
|---|---|---|
| AC-001-1 page rendered on the server and hydrated | `server::tests::root_serves_rendered_app_with_hydration_script`, `app::tests::app_renders_title_and_counter_at_zero`; the counter working after hydration by a recorded browser check (T001-04) | tests, manual check |
| AC-001-2 `GET /health` returns `ok` | `server::tests::health_ok` | test |
| AC-001-3 public URL serves the page and `/health` | `scripts/check-app.sh` against the live service (T001-07, T001-13) | script after each deploy |
| AC-001-4 min 0, max 3, concurrency 80, 1 vCPU, 512 MiB | `scripts/check-app.sh` reads the caps back at service and revision level | script after each deploy |
| AC-001-5 crate moves from `s1` to `s2`, `s1` turns into a grey ghost | `scenes::ownership::tests::test_ac001_5_crate_waits_on_s1_until_play`, `scenes::ownership::tests::test_ac001_5_play_moves_crate_to_s2_and_s1_becomes_a_ghost`; the page by `app::spike::tests::spike_page_renders_canvas_code_labels_and_play` and `server::tests::spike_route_serves_the_scene_page`; in the browser by recorded checks (T001-12, T001-16) | tests, manual check |
| AC-001-6 scene under 8 MB after wasm-opt and Brotli | `xtask` `size::tests` (below, at and over the budget); CI job `wasm` builds both modules and runs `size-check` on every pull request | tests, CI gate |
| AC-001-7 interactive under 3 s at 60 fps | Scripted Playwright measurement, docs/02 §Spikes: deployed page (T001-13), local release build with throttling (T001-17) | measurement |
| AC-001-8 measurements recorded, ADR-003 decided | docs/02 §Spikes; ADR-003 Accepted, 2026-12-03 | builder's decision |
| AC-001-9 CI gates on every pull request | `.github/workflows/ci.yml`; pull request #1, run `47067534631` | CI run |
| AC-001-10 art direction on WebGPU and WebGL2, screenshots approved | `scenes::ownership::tests::test_ac001_10_straps_take_the_new_owners_colour`, the motion-rule tests in `scenes::ownership::tests`, `scenes::ownership::tests::scene_has_one_directional_light_for_webgl2`; screenshots approved by the builder (`docs/assets/t001-16-ownership-*.png`) | tests, builder's review |

## Gaps

- Templates, each with a status line naming its owner: 06 (`/crew-llm`), 12 (`/crew-design`, before
  003; §7 scene art direction is filled), 14 (`/crew-security`, before 006), 17 (no owner yet). Partly filled from spec 001: 10, 11, 13, 15.
- No automated layer check: imports are only checked in review (docs/13 §2).
- Coverage floors in docs/15 are not enforced: no coverage tool in the check command yet.
- No contract test: nothing checks the routes against `contracts/openapi.yaml`.
- Cloud Build keeps no layer cache: every deploy rebuilds all dependencies, and a build must finish
  within about an hour (registry token), so deploys use `e2-highcpu-8` (docs/16 §2).
- The check command never compiles the browser builds (`app` with `hydrate`, `scenes` for wasm32);
  only CI job `wasm` does (T001-14). Locally they are checked by hand, as for T001-04, T001-10, T001-12
  and T001-16.
- The spike page lacks reduced motion and captions (NFR-003, docs/11 §4); spec 003 owns them.
- No automated browser test: hydration (AC-001-1) and the scene starting in the page (AC-001-5) are
  recorded manual checks. The browser test layer is chosen by spec 003 (docs/15 §1).
- AC-001-3 and AC-001-4 are checked by `scripts/check-app.sh` after a deploy, not in CI.
- The measurement and screenshot scripts behind AC-001-7 and AC-001-10 are not in the repository
  (throwaway Playwright scripts, docs/02 §Spikes); a re-measure starts by rewriting them. No task.
- The app bundle (`/pkg/rustacean-3d.wasm`, 450 KB) is served uncompressed; cargo-leptos `--precompress`
  would add Brotli copies (docs/02 §Spikes, T001-13). No task yet.
- Product name is open (`01` §9). Region decided: `asia-southeast1`.
- Shared GCP project (`cloud-hack2skill`): IAM is shared with other apps, and no budget alert exists
  yet; the label-filtered budget is spec 009 (ADR-005 amendment).
