# 02 — Research

> Facts with sources. Confidence: **verified** (primary source or reproduced) · **partially verified** ·
> **unverified**. Dates matter: prices and limits change.

## Summary: what changed in our assumptions
| Assumption (where) | Finding | Decision affected |
|---|---|---|
| A small VPS with SQLite is cheapest | On GCP, Firestore's daily free quota plus Cloud Run's free tier covers 1,000 users at near zero | ADR-005, ADR-006 |
| Google STT is simplest on GCP | Per-minute pricing would be the largest line item; whisper-rs on Cloud Run is cheaper | ADR-008 |
| Cloud CDN for assets | Needs a load balancer (about USD 18/month); public Cloud Storage objects are edge-cached already | ADR-005 |
| An official Rust Firestore client exists | Not yet; `firestore` (abdolence) is the de facto crate | ADR-006 |

## Findings

### Crate and package versions
| Fact | Source | Checked on | Confidence |
|---|---|---|---|
| bevy 0.20.1, leptos 0.8.23, dioxus 0.7.10, axum 0.8.9, wgpu 30.0.2 | crates.io API | 2026-12-02 | verified |
| firestore 0.67.0, gcloud-sdk 0.34.1, google-cloud-speech-v2 1.16.0 | crates.io API | 2026-12-02 | verified |
| whisper-rs 0.16.0, piper-rs 0.2.0, ort (latest), oauth2 5.0.0, axum-extra 0.12.6, jsonwebtoken 12.0.0 | crates.io API | 2026-12-02 | verified |
| three 0.187.0, @react-three/fiber 9.8.2 | npm registry | 2026-12-02 | verified |

### GCP pricing and free tiers
| Fact | Source | Checked on | Confidence |
|---|---|---|---|
| Cloud Run request-based billing free tier: 180,000 vCPU-s, 360,000 GiB-s, 2M requests per month, per billing account | https://cloud.google.com/run/pricing | 2026-12-02 | verified |
| Firestore free quota: 1 GiB stored, 50,000 reads, 20,000 writes, 20,000 deletes per day, 10 GiB egress per month; one free database per project | https://cloud.google.com/firestore/pricing | 2026-12-02 | verified |
| Cloud Storage egress outside US free tier about USD 0.12/GB | GCP pricing pages | 2026-12-02 | partially verified |

### Workflow tools
| Fact | Source | Checked on | Confidence |
|---|---|---|---|
| ui-ux-pro-max has stack guides incl. Three.js and HTML + Tailwind; no Leptos | https://github.com/nextlevelbuilder/ui-ux-pro-max-skill | 2026-12-02 | verified |
| ponytail: minimal-code ladder prompt, review and audit commands | https://github.com/DietrichGebert/ponytail | 2026-12-02 | verified |
| karpathy skills: one CLAUDE.md with four principles | https://github.com/multica-ai/andrej-karpathy-skills | 2026-12-02 | verified |
| caveman: terse output and read-less token saver | https://github.com/JuliusBrussee/caveman | 2026-12-02 | verified |
| rea: reverse-engineering MCP for binaries, apps, websites; not needed here | https://github.com/morluto/rea | 2026-12-02 | verified |

## Spikes
### Bevy ownership scene size (spec 001, T001-10), measured 2026-12-03
`cargo xtask build-scenes` on the builder's Mac (Apple M4), Bevy 0.20.1 with the minimal feature set,
profile `wasm-release` (`opt-level = "z"`, fat LTO, 1 codegen unit, `panic = "abort"`), wasm-bindgen
0.2.130, wasm-opt 0.133 `-Oz`, Brotli quality 11 window 24. Budget: 8 MB compressed (NFR-001).

| Renderer | cargo `.wasm` | after wasm-opt `-Oz` | after Brotli | JS glue (raw) |
|---|---|---|---|---|
| WebGL2 | 34,026,691 B | 13,527,717 B | 2,802,037 B | 102,346 B |
| WebGPU | 31,783,509 B | 11,943,772 B | 2,326,839 B | 109,462 B |

With the `play()` export for the page (T001-12), same day: WebGL2 2,808,834 B, WebGPU 2,328,803 B after
Brotli (`cargo xtask size-check`: 35.1 % and 29.1 % of the budget).

### Bevy ownership scene load time and frame rate (spec 001, T001-13), measured 2026-12-03
Live `rustacean-app` revision `rustacean-app-00003-ldc` (image `5fbced0`, `asia-southeast1`), opened
from the builder's MacBook Air (Apple M4, built-in Retina display) over the builder's broadband: TCP
connect about 10 ms to Google's edge, the 2.8 MB WebGL2 module downloaded at 140–170 Mbit/s (curl).
Chrome 158.0.8127.107 driven by a Playwright script. WebGPU adapter `apple metal-3`; WebGL2 renderer
`ANGLE Metal Renderer: Apple M4`, forced by hiding `navigator.gpu`. Every run starts a new browser with
an empty profile (no HTTP cache, no shader cache); the server is warm unless stated.

- **Ready**: the page says "Scene ready" and Play is enabled.
- **Time to interactive (TTI)**: the first canvas screenshot after Ready that shows the scene, counted
  from navigation start. Screenshots come about every 0.2 s, so TTI is an upper bound.
- **fps**: `requestAnimationFrame` callbacks per second over 3 s idle and 1.5 s while the move plays;
  **worst frame** is the longest gap between two callbacks.
- **Throttled**: Chrome DevTools network emulation, 40 ms added latency.

| Runs | Renderer | n | Ready, median | TTI, median (worst) | fps idle / playing | Worst frame |
|---|---|---|---|---|---|---|
| Unthrottled, headless | WebGPU | 5 | 763 ms | 1,089 ms (1,251) | 60 / 60 | 16.8 ms |
| Unthrottled, headless | WebGL2 | 5 | 607 ms | 926 ms (992) | 60 / 60 | 16.8 ms |
| Unthrottled, window, pixel ratio 1 | WebGPU | 1 | 619 ms | 966 ms | 60 / 60 | 17.8 ms |
| Unthrottled, window, pixel ratio 1 | WebGL2 | 1 | 749 ms | 1,096 ms | 60 / 60 | 17.6 ms |
| Unthrottled, window, pixel ratio 2 (canvas 1920 × 1080) | WebGPU | 1 | 370 ms | 817 ms | 60 / 60 | 17.7 ms |
| Unthrottled, window, pixel ratio 2 (canvas 1920 × 1080) | WebGL2 | 1 | 410 ms | 1,190 ms | 60 / 60 | 17.7 ms |
| 25 Mbit/s | WebGPU | 3 | 1,272 ms | 1,639 ms (1,843) | 60 / 60 | 16.8 ms |
| 25 Mbit/s | WebGL2 | 3 | 1,445 ms | 1,766 ms (1,941) | 60 / 60 | 16.8 ms |
| 10 Mbit/s | WebGPU | 3 | 2,889 ms | 3,238 ms (3,460) | 60 / 60 | 16.8 ms |
| 10 Mbit/s | WebGL2 | 3 | 3,161 ms | 3,480 ms (3,559) | 60 / 60 | 16.8 ms |

Transfers on an unthrottled run: the HTML arrives in 70–90 ms; the app bundle
`/pkg/rustacean-3d.wasm` is 450,429 B, sent **uncompressed**, in about 260 ms; the scene module is
2,327,275 B (WebGPU) or 2,801,448 B (WebGL2) with Brotli, in 110–140 ms.

Cloud Run cold start (spec edge case): after 20 minutes with no requests, one WebGPU run at
06:47:54 UTC. The logs show "Starting new instance" for that request and the server's "listening"
line 0.24 s later; Cloud Run recorded 214 ms for the request. In the browser the HTML took 436 ms
(70–90 ms warm) and TTI was 1,534 ms (1,089 ms warm median), still under 3 s.

Findings:
1. On the builder's broadband the scene is interactive in 0.7–1.3 s and holds 60 fps, idle and
   playing, on both renderers, at pixel ratio 1 and 2. AC-001-7 passes.
2. The download decides the time. At 25 Mbit/s TTI stays under 2 s; at 10 Mbit/s it passes 3 s
   (3.2–3.6 s), because about 3.3 MB must arrive first.
3. The app bundle is not compressed: 450 KB, up from 117 KB before the router and spike page
   (T001-12). cargo-leptos has a `--precompress` flag that writes gzip and Brotli copies for release
   builds, which `leptos_axum` already serves; not done yet (gap in docs/20).
4. Lighthouse is not used for this number. Lighthouse 10 removed TTI from its score
   ([What's new in Lighthouse 10](https://developer.chrome.com/blog/lighthouse-10-0)), and its TTI
   measures a quiet main thread, not when a canvas scene draws. NFR-001's check is the script above.

### Rebuilt ownership scene, re-measured locally (spec 001, T001-17), measured 2026-12-03
The scene rebuilt to the art direction (`12` §7, T001-16, commit `ecd09a4`), served on the builder's
Mac by a release build (`cargo leptos serve --release`), not deployed (`16` §5). Same script, browser
and definitions as T001-13 above, except that "playing" now counts frames over the 3 s move.
Chrome DevTools network emulation adds 40 ms latency at every speed; 150 Mbit/s stands in for the
builder's broadband (140–170 Mbit/s measured in T001-13). Headless, pixel ratio 1, canvas 960 × 540,
unless stated. The local server sends the same bytes as Cloud Run: scene module with Brotli, app
bundle uncompressed.

| Runs | Renderer | n | Ready, median | TTI, median (worst) | T001-13 TTI, median | fps idle / playing | Worst frame |
|---|---|---|---|---|---|---|---|
| 150 Mbit/s | WebGPU | 3 | 483 ms | 884 ms (940) | 1,089 ms (unthrottled) | 60 / 60 | 16.8 ms |
| 150 Mbit/s | WebGL2 | 3 | 511 ms | 984 ms (987) | 926 ms (unthrottled) | 60 / 60 | 16.8 ms |
| 150 Mbit/s, window, pixel ratio 2 (canvas 1920 × 1080) | WebGPU | 1 | 489 ms | 1,207 ms | 817 ms | 60 / 60 | 17.7 ms |
| 150 Mbit/s, window, pixel ratio 2 (canvas 1920 × 1080) | WebGL2 | 1 | 520 ms | 1,290 ms | 1,190 ms | 60 / 60 | 17.7 ms |
| 25 Mbit/s | WebGPU | 3 | 1,248 ms | 1,656 ms (1,683) | 1,639 ms | 60 / 60 | 16.8 ms |
| 25 Mbit/s | WebGL2 | 3 | 1,395 ms | 1,872 ms (1,876) | 1,766 ms | 60 / 60 | 16.8 ms |
| 10 Mbit/s | WebGPU | 3 | 2,702 ms | 3,108 ms (3,142) | 3,238 ms | 60 / 60 | 16.8 ms |
| 10 Mbit/s | WebGL2 | 3 | 3,074 ms | 3,543 ms (3,554) | 3,480 ms | 60 / 60 | 16.8 ms |

Transfers (150 Mbit/s run): scene module 2,407,443 B (WebGPU) or 2,880,364 B (WebGL2) with Brotli,
194–216 ms; app bundle `/pkg/rustacean-3d.wasm` 450,646 B uncompressed, 71 ms; HTML 44–45 ms.

Findings:
1. The visual pass costs 72–79 KB with Brotli (`12` §7.9) and changes load time by about as much as
   run-to-run noise: at the throttled speeds TTI moved by −130 to +106 ms against T001-13. Interactive
   in under 1.3 s at broadband speed and under 2 s at 25 Mbit/s; 60 fps idle and playing on both
   renderers. AC-001-6 and AC-001-7 still pass.
2. The 10 Mbit/s case still passes 3 s, as in T001-13: the download decides it.
3. WebGPU and WebGL2 now draw the same image (screenshots and pixel contrast in T001-16): poster,
   mid-flight, hand-off and end on [WebGPU](assets/t001-16-ownership-webgpu.png) and
   [WebGL2](assets/t001-16-ownership-webgl2.png).

| Question | Why it needs a prototype | Time box | Owner | Outcome |
|---|---|---|---|---|
| Can one Bevy ownership scene ship under 8 MB compressed and be interactive in under 3 s on a MacBook Air? | Bundle size depends on features used, wasm-opt and Brotli; only a build tells | 1 week | Fadly | Size: yes, 2.3–2.8 MB (above). Load time and fps: yes, interactive in 0.7–1.3 s at 60 fps (above). Visual quality: scene rebuilt to `12` §7 (T001-16), approved by the builder from screenshots ([WebGPU](assets/t001-16-ownership-webgpu.png), [WebGL2](assets/t001-16-ownership-webgl2.png)); re-measured locally with no regression (above). ADR-003 Accepted (Bevy), 2026-12-03 |
| Is Kokoro narration quality good enough? | Subjective; needs 3 sample lessons | 2 days | Fadly | Pending (spec 002) |
| whisper base model accuracy on Rust terms and cold start on Cloud Run | Depends on model size and CPU | 2 days | Fadly | Pending (M2) |
