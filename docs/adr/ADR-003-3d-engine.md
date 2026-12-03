# ADR-003 — 3D engine: Bevy in WebAssembly, gated by a spike

**Status:** Accepted 2026-12-03 (proposed 2026-12-02) · **Deciders:** Fadly

## Context
Scenes are the core of the product. Rust-first (P11) favours Bevy, but Bevy's WASM output is large and NFR-001 caps a lesson's 3D payload at 8 MB compressed and 3 s to interactive.

## Options considered
| Option | What it costs | What it gives |
|---|---|---|
| **Bevy 0.20 (WASM)** (chosen after the spike) | Large WASM; breaking releases every ~3 months | Full engine: ECS, animation, picking, 3D text; WebGPU and WebGL2; best Rust learning value |
| three.js r187 | Scene code in JS; needs a JS bridge | Mature, small (~170 KB gz), huge ecosystem |
| three-d 0.19 | No animation system; small community | Rust, much smaller WASM |
| react-three-fiber | Pulls React into a Leptos app | Fast prototyping |

## Decision
Build one chapter-4 ownership scene in Bevy in spec 001. Accept Bevy if it ships under 8 MB compressed (wasm-opt -Oz, Brotli, minimal Bevy features) and is interactive in under 3 s on a MacBook Air. Otherwise fall back to three.js driven from Leptos.

Amendment 2026-12-03 (Fadly): the measured spike scene passed size and load time but was too basic
to judge looks, so visual quality is a third criterion. The scene is rebuilt to the art direction in
`docs/12` §7 (soft studio toy) and must still pass the first two; the builder judges screenshots
(spec 001, AC-001-10).

## Result (2026-12-03)
Accepted by the builder on the measured numbers and the screenshots (spec 001, AC-001-8, AC-001-10):
- Size: 2,407,443 B (WebGPU) and 2,880,364 B (WebGL2) with Brotli, 30.1 % and 36.0 % of the 8 MB
  budget, with bloom and easing curves (`docs/12` §7.9).
- Load time: interactive in 0.9–1.3 s at broadband speed and 1.7–1.9 s at 25 Mbit/s, on a release
  build with Chrome network throttling; 0.7–1.3 s on the deployed page in T001-13. Over 3 s only at
  10 Mbit/s. 60 fps idle and playing on both renderers (`docs/02` §Spikes).
- Visual quality: the ownership scene rebuilt to the soft studio toy style looks the same on WebGPU
  and WebGL2; the builder approved the screenshots
  ([WebGPU](../assets/t001-16-ownership-webgpu.png), [WebGL2](../assets/t001-16-ownership-webgl2.png)).

## Consequences
- Good: decision made on measured numbers before any lesson is built.
- Bad: one week spent before lesson work; Bevy upgrades each quarter.
- Bad: WebGL2 limits shape every scene: one directional light, one shadow cascade, no SSAO,
  atmosphere or auto exposure (`docs/12` §7.9).
- Good: scenes stay in Rust; no JavaScript 3D library (constitution P11).

## How to revisit
Supersede it if a lesson scene cannot stay under 8 MB compressed or 3 s to interactive, if a needed
effect works only on WebGPU while WebGL2 users still matter, or if a Bevy upgrade breaks the scenes
for longer than a spec.
