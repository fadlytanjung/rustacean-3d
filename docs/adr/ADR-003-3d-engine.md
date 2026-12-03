# ADR-003 — 3D engine: Bevy in WebAssembly, gated by a spike

**Status:** Proposed · **Date:** 2026-12-02 · **Deciders:** Fadly

## Context
Scenes are the core of the product. Rust-first (P11) favours Bevy, but Bevy's WASM output is large and NFR-001 caps a lesson's 3D payload at 8 MB compressed and 3 s to interactive.

## Options considered
| Option | What it costs | What it gives |
|---|---|---|
| **Bevy 0.20 (WASM)** (chosen, pending spike) | Large WASM; breaking releases every ~3 months | Full engine: ECS, animation, picking, 3D text; WebGPU and WebGL2; best Rust learning value |
| three.js r187 | Scene code in JS; needs a JS bridge | Mature, small (~170 KB gz), huge ecosystem |
| three-d 0.19 | No animation system; small community | Rust, much smaller WASM |
| react-three-fiber | Pulls React into a Leptos app | Fast prototyping |

## Decision
Build one chapter-4 ownership scene in Bevy in spec 001. Accept Bevy if it ships under 8 MB compressed (wasm-opt -Oz, Brotli, minimal Bevy features) and is interactive in under 3 s on a MacBook Air. Otherwise fall back to three.js driven from Leptos.

Amendment 2026-12-03 (Fadly): the measured spike scene passed size and load time but was too basic
to judge looks, so visual quality is a third criterion. The scene is rebuilt to the art direction in
`docs/12` §7 (soft studio toy) and must still pass the first two; the builder judges screenshots
(spec 001, AC-001-10).

## Consequences
- Good: decision made on measured numbers before any lesson is built.
- Bad: one week spent before lesson work; Bevy upgrades each quarter.

## How to revisit
After the spike, set this ADR to Accepted (Bevy) or supersede it (three.js) with the measured numbers.
