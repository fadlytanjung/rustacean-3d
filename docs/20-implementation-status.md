# 20 — Implementation status

> What is actually built. Updated in the **same commit** as any change that adds, completes or
> removes a component. Statuses: **Specified** → **In progress** → **Built** (tests green, suite
> named) → **Deployed** · **Partial** (built without a test that would catch a regression) ·
> **Cut** (deliberately dropped, with reason).

_Last updated: 2026-12-03 — T001-14 CI workflow written; first pull-request run pending._

## Components

| Component | Spec | Status | Notes (tests, deviations) |
|---|---|---|---|
| Repository, docs skeleton, agent guide | — | Built | `anycrew init`, preset `rust-leptos-bevy` |
| Docs: constitution, 01–05, 09, 16, 19, ADR-001 to 010 | — | Built | From the SDD review doc, 2026-12-02 |
| Workspace, hello page, Cloud Run deploy, Bevy spike | 001 | In progress | Slice 1 done (T001-01 to T001-04): AC-001-1 by `server::tests::root_serves_rendered_app_with_hydration_script`, `app::tests::app_renders_title_and_counter_at_zero` and a recorded browser check; AC-001-2 by `server::tests::health_ok`. Request logs built. T001-05: `Dockerfile` builds and runs locally (arm64, 64.1 MB). T001-06: registry repo in shared project `cloud-hack2skill` (docs/16 §8). T001-07: hello page Deployed on Cloud Run `rustacean-app` (`asia-southeast1`), caps and `/health` checked by `scripts/check-app.sh` (AC-001-3, AC-001-4). T001-08/09: `scenes` crate runs the ownership move scene natively, Space to play (`scenes::ownership::tests`, AC-001-5 scene part). T001-10: `cargo xtask build-scenes` builds WebGL2 and WebGPU modules, 2.80 MB and 2.33 MB with Brotli (docs/02 §Spikes). T001-11: `cargo xtask size-check` fails at or over 8,000,000 B (`xtask` `size::tests`, AC-001-6). T001-12: `/spike/ownership` starts the scene from Rust on WebGPU or WebGL2 and Play moves the crate (`app` `spike::tests`, `server::tests::spike_route_serves_the_scene_page`, recorded browser check; AC-001-5). T001-13: the image builds the scene modules and `/spike/ownership` is Deployed (revision `rustacean-app-00003-ldc`; `check-app.sh` checks both modules); interactive in 0.7–1.3 s at 60 fps on WebGPU and WebGL2, 1.5 s on a Cloud Run cold start (docs/02 §Spikes, AC-001-7). T001-15: scene art direction in docs/12 §7 and the `scene-design` skill (docs only). T001-16: the ownership scene rebuilt to docs/12 §7 (`scenes::ownership::tests`, 20 tests, AC-001-5 and AC-001-10 by name); 2.88 MB WebGL2 and 2.41 MB WebGPU with Brotli; 60 fps and the same look on both renderers in a local browser check; not yet deployed. T001-17: re-measured on a local release build with network throttling, no regression against T001-13 (docs/02 §Spikes, AC-001-6, AC-001-7); the builder approved the screenshots (AC-001-10) and accepted ADR-003, Bevy (AC-001-8). T001-14: `.github/workflows/ci.yml` written (jobs `check` and `wasm`, docs/16 §3) and its commands checked locally, including a Linux cross-check; AC-001-9 needs its first run on a pull request, and the repository is not on GitHub yet. Next: that run, T001-99; spec 001 is deployed once it is complete locally (docs/16 §5). |
| Content pipeline, lesson player, auth, quiz + progress, guardrails | 002–004, 006, 009 | Not specified | M1 |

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
- The app bundle (`/pkg/rustacean-3d.wasm`, 450 KB) is served uncompressed; cargo-leptos `--precompress`
  would add Brotli copies (docs/02 §Spikes, T001-13). No task yet.
- Product name is open (`01` §9). Region decided: `asia-southeast1`.
- Shared GCP project (`cloud-hack2skill`): IAM is shared with other apps, and no budget alert exists
  yet; the label-filtered budget is spec 009 (ADR-005 amendment).
