# 16 — Infrastructure & deployment

## 1. Environments
| Environment | Purpose | Differences |
|---|---|---|
| Local | Development (`cargo leptos watch`) | Firestore emulator; Playground or local runner; fake STT |
| Production (GCP, one project) | The only deployed environment | Previews are tagged revisions with no traffic |

## 2. Build
- `app`: `cargo leptos build --release` in a multi-stage `Dockerfile` with cargo-chef caching;
  final image distroless.
  - Stages: `chef` (toolchain from `rust-toolchain.toml`, cargo-chef, cargo-leptos), `planner`
    (dependency recipe), `builder` (dependencies cooked for the server and for WebAssembly, then
    `cargo xtask build-scenes`, `cargo xtask size-check` (an over-budget scene fails the image build),
    and `cargo leptos build --release`), runtime `gcr.io/distroless/cc-debian13:nonroot` with the
    `server` binary and `site/`, running as a non-root user with no shell.
  - Debian 13 for both build and runtime: the prebuilt `wasm-bindgen` that cargo-leptos downloads
    needs glibc 2.38 or newer, and Debian 12 has 2.36 (found in T001-05).
  - Cloud Run runs `linux/amd64`. On an Apple-silicon Mac, `docker build` makes an `arm64` image
    that is only good for local checks. The deployed image is built for `linux/amd64` on Cloud Build
    by `scripts/deploy-app.sh` (machine `e2-highcpu-8` by default, override with `BUILD_MACHINE`).
    Cloud Build keeps no layer cache yet, so every deploy is a full build (gap in docs/20).
  - A build must finish within about an hour. Cloud Build's registry token expires then, and the
    next registry call fails with `unauthorized: authentication failed`. On `e2-standard-2` the
    image took 38 min before the scene modules (builds `e0f74e34`, `d946ce7e`) and about 80 min with
    them; builds `3365dd3c` (80 min) and `b7aef5f9` (76 min) failed pulling the runtime base at the
    end. So the default moved from `e2-standard-2` to `e2-highcpu-8` (builder's choice, 2026-12-03,
    T001-13): about USD 0.016 a minute against USD 0.006, whose free minutes are shared with the
    other apps on the billing account.
- Always build `server` and the browser bundle together with `cargo leptos`. A plain `cargo build`
  gives a server whose HTML does not match the bundle: cargo-leptos sets `LEPTOS_OUTPUT_NAME` at
  compile time and, in dev builds, `--cfg erase_components`. Seen in T001-04: the page asked for
  `rustacean-3d_bg.wasm` (404), then failed to hydrate.
- `runner`: Rust toolchain image (stable, no network at run time).
- `stt`: Rust binary plus whisper base model, distroless.
- Scenes: `cargo xtask build-scenes` writes `public/scenes/<webgl2|webgpu>/` (`scenes.js`,
  `scenes_bg.wasm`, `scenes_bg.wasm.br`; git-ignored), one module per renderer (T001-10). cargo-leptos
  copies `public/` to the site root, so run `build-scenes` before `cargo leptos watch` to see
  `/spike/ownership` (T001-12). The image builds its own (T001-13, builder's choice); `.dockerignore`
  keeps local ones out so the image never ships modules built on the Mac.
- Content: `cargo xtask build-content` writes hashed assets and uploads with `gcloud storage rsync`.

## 3. Pipeline
GitHub Actions with Workload Identity Federation (no JSON keys):
1. Gates, `.github/workflows/ci.yml` (T001-14), on every pull request, on pushes to `main` and by
   hand. Two jobs in parallel on `ubuntu-24.04`, each capped at 60 minutes:
   - `check`: the check command as written in AGENTS.md (`cargo fmt --all --check`, clippy
     `-D warnings` on all targets, `cargo nextest run --workspace`).
   - `wasm`: clippy for the browser builds the check command never compiles (`app` with `hydrate`,
     `scenes` with `webgl2` and with `webgpu`, all `wasm32-unknown-unknown`), then
     `cargo xtask build-scenes` and `cargo xtask size-check`.
   The toolchain comes from `rust-toolchain.toml` (`rustup toolchain install`). Third-party actions
   are pinned to a commit: `actions/checkout` v7.0.1, `Swatinem/rust-cache` v2.9.3 (caches `~/.cargo`
   and `target/`), `taiki-e/install-action` v2.90.12 (installs `cargo-nextest` 0.9.152). The token is
   read-only and the jobs use no secrets. Linux needs Bevy's `x11` feature for `winit` to compile;
   `crates/scenes/Cargo.toml` adds it for Linux only.
2. `xtask build-content --check` (rustc claims).
3. Build and push images to Artifact Registry (keep last 5).
4. Pull request: deploy tagged revision `--tag pr-N --no-traffic`.
5. `main`: deploy and shift 100% traffic after a smoke check.

## 4. Configuration
| Variable | Purpose | Default | Secret? |
|---|---|---|---|
| `LEPTOS_SITE_ADDR` | Address and port `server` listens on | `127.0.0.1:3000` (Cargo.toml metadata); Cloud Run needs `0.0.0.0:8080` | no |
| `LEPTOS_SITE_ROOT` | Folder holding the browser bundle (`pkg/`) | `.`; cargo-leptos sets `target/site` | no |
| `LEPTOS_ENV` | `DEV` or `PROD` | `DEV`; the container sets `PROD` | no |
| `RUST_LOG` | Log filter (`tracing-subscriber` syntax) | `info` | no |
| `REGION` | GCP region for every service, the registry and Firestore (deploy scripts only) | `asia-southeast1` | no |
| `GCP_PROJECT` | Project id | `cloud-hack2skill` (shared, ADR-005 amendment) | no |
| `FIRESTORE_DATABASE` | Database id | `rustacean-3d` (`(default)` belongs to another app in the shared project) | no |
| `ASSETS_BASE_URL` | Public bucket URL | — | no |
| `RUNNER_URL` | `runner` service URL | — | no |
| `RUNNER_MODE` | `playground` or `own` | `playground` | no |
| `STT_URL` | `stt` service URL | — | no |
| `GITHUB_CLIENT_ID` | OAuth app id | — | no |
| `GITHUB_CLIENT_SECRET` | OAuth app secret | — | yes (Secret Manager) |
| `COOKIE_KEY` | 64-byte key for encrypted cookies | — | yes (Secret Manager) |
| `RUNS_PER_DAY`, `VOICE_SECONDS_PER_DAY` | Per-user limits | 60, 300 | no |

## 5. Deploy
When: a spec is built, checked and measured locally first (`cargo leptos serve`; release build and
Chrome network throttling for load times). It is deployed once its tasks are done locally, with the
builder's go; not after every task (builder's decision, 2026-12-03). An image build takes about 43
minutes of Cloud Build (§2).

Caps are set at both levels: `--max` caps the whole service (all revisions together; Cloud Run
defaults it to 20), `--max-instances` caps each revision. `scripts/check-app.sh` reads both back.
Cloud Run service names carry a `rustacean-` prefix and every resource the label `app=rustacean-3d`,
because the project is shared with other apps (ADR-005 amendment).
```bash
gcloud run deploy rustacean-app --image $REGION-docker.pkg.dev/$GCP_PROJECT/rustacean/app:$SHA \
  --region $REGION --labels app=rustacean-3d --min 0 --max 3 --min-instances 0 --max-instances 3 --concurrency 80 \
  --cpu 1 --memory 512Mi --set-secrets GITHUB_CLIENT_SECRET=github-client-secret:latest,COOKIE_KEY=cookie-key:latest
gcloud run deploy rustacean-runner --image .../runner:$SHA --region $REGION --labels app=rustacean-3d --no-allow-unauthenticated \
  --min-instances 0 --max-instances 2 --concurrency 2 --cpu 2 --memory 2Gi \
  --network $VPC --subnet $SUBNET --vpc-egress all-traffic   # VPC has no NAT: no egress
gcloud run deploy rustacean-stt --image .../stt:$SHA --region $REGION --labels app=rustacean-3d --no-allow-unauthenticated \
  --min-instances 0 --max-instances 1 --concurrency 2 --cpu 2 --memory 2Gi
```

## 6. Roll back
`gcloud run services update-traffic rustacean-app --to-revisions <previous>=100`. Content assets are
immutable and hashed, so old revisions keep working.

## 7. Cost guardrails
1. Max-instance caps (above) are the hard compute limit; over the cap, Cloud Run returns 429.
2. Per-user and per-IP limits in `server` (`docs/05` §6).
3. Budget alerts at USD 10 and 20 a month, filtered on the label `app=rustacean-3d` because the
   project is shared (spec 009). Not set up yet.
4. At USD 30, the budget's Pub/Sub topic triggers a small function that sets `runner` and `stt`
   ingress to `internal`. Lessons and quizzes keep working.
5. Estimated monthly cost at 1,000 users: about USD 5 to 15 (see the SDD cost table).
6. CI minutes: each job stops after 60 minutes, and a new push cancels the run it replaces
   (`concurrency` in `ci.yml`). GitHub-hosted runners are free for public repositories; private ones
   draw on the account's included minutes. The repository is public. The first run, with no cache,
   took 15 minutes (`check`) and 22 minutes (`wasm`), run `47067534631`, 2026-12-03.

## 8. Setup record
What exists in GCP, created by hand (T001-06). Read-only checks first, 2026-12-03.

| Item | Value | How |
|---|---|---|
| Project | `cloud-hack2skill`, existing and shared with other apps; billing enabled | Builder's choice |
| APIs | `run`, `artifactregistry`, `cloudbuild`, `billingbudgets`, `firestore`, `storage`, `secretmanager` | Already enabled |
| Artifact Registry | `asia-southeast1-docker.pkg.dev/cloud-hack2skill/rustacean`, label `app=rustacean-3d` | `gcloud artifacts repositories create rustacean --repository-format=docker --location=asia-southeast1 --labels=app=rustacean-3d` |
| Image cleanup | Keep the 5 most recent versions, delete the rest (not a dry run) | `gcloud artifacts repositories set-cleanup-policies rustacean --policy=… --no-dry-run` |
| Name checks | No Cloud Run service or repo named `app`, `rustacean*` existed; Firestore `(default)` is in use by another app | `gcloud run services list`, `gcloud firestore databases list` |
| Budget | Not created; label-filtered budget is spec 009 | — |
| Cloud Run service | `rustacean-app`, `asia-southeast1`, public, label `app=rustacean-3d`; caps as §5 at service and revision level | `scripts/deploy-app.sh` (T001-07, 2026-12-03); `scripts/check-app.sh` reads it back |
| GitHub repository | Public, `fadlytanjung/rustacean-3d` (builder's choice, 2026-12-03); CI as §3 | Before the first push the history was rewritten so commits carry the builder's GitHub noreply address instead of a personal email |

Image tags are the short commit hash at build time. The images built before that rewrite keep their
tags, which no longer match a commit: `app:63d8412` is now commit `867d85e`, `app:2f2ae9a` is
`a749d0f`, `bd3d652` is `be2aeb3`, `5fbced0` is `402cef2`.

## 9. Runbook
| Symptom | Check | Action |
|---|---|---|
| 429s on `app` | Cloud Run instance count at max | Expected under load; raise max only after a cost check |
| Code runs fail with "runner paused" | Budget cutoff fired | Review billing; set `runner` ingress back to `all` |
| Firestore cost rising | Firestore usage dashboard | Check per-user limits; look for a retry loop |
| Cloud Build fails with `unauthorized: authentication failed` at a registry step | Build duration over about an hour (`gcloud builds describe`) | Use a faster `BUILD_MACHINE` or shorten the build (§2) |
