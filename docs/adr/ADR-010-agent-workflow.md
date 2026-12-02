# ADR-010 — Agent workflow: anycrew plus selected skills

**Status:** Proposed · **Date:** 2026-12-02 · **Deciders:** Fadly

## Context
The platform is built mostly by AI agents while the builder learns Rust. Five outside tools were reviewed.

## Options considered
| Option | What it costs | What it gives |
|---|---|---|
| **anycrew** (backbone) | — | SDD lifecycle, 17 agents, model tiers |
| **ui-ux-pro-max** (design phase) | No Leptos guide | Design system, HTML + Tailwind and Three.js guides |
| **ponytail** (review pass, not always on) | Can golf away idioms | Less AI bloat |
| karpathy guidelines (folded into AGENTS.md) | Duplicates anycrew rules if installed | Good principles |
| caveman (narrow: scout, doc-writer, release, test logs) | Hurts explanations if always on | Fewer tokens |
| rea | Not needed for a greenfield build | Reverse engineering |

## Decision
Use anycrew with the `rust-leptos-bevy` preset (`.anycrew/preset.json`). Learning-mode and keep-it-small rules live in `AGENTS.md`. ui-ux-pro-max runs in `/crew-design`; ponytail-review runs after `/crew-implement`; caveman only for low-tier agents; rea skipped.

## Consequences
- Good: one method; learning built into the loop.
- Bad: tools are installed per machine; versions drift.

## How to revisit
Revisit after M1: did learning mode slow delivery too much?
