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

| Question | Why it needs a prototype | Time box | Owner | Outcome |
|---|---|---|---|---|
| Can one Bevy ownership scene ship under 8 MB compressed and be interactive in under 3 s on a MacBook Air? | Bundle size depends on features used, wasm-opt and Brotli; only a build tells | 1 week | Fadly | Size: yes (below). Load time and fps: pending (T001-13) |
| Is Kokoro narration quality good enough? | Subjective; needs 3 sample lessons | 2 days | Fadly | Pending (spec 002) |
| whisper base model accuracy on Rust terms and cold start on Cloud Run | Depends on model size and CPU | 2 days | Fadly | Pending (M2) |
