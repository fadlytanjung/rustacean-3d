# ADR-002 — Web framework: Leptos on Axum

**Status:** Proposed · **Date:** 2026-12-02 · **Deciders:** Fadly

## Context
The app needs server rendering, hydration, server-side Rust for quizzes and auth, and should teach idiomatic Rust. Desktop and mobile apps are not goals.

## Options considered
| Option | What it costs | What it gives |
|---|---|---|
| **Leptos 0.8 + Axum 0.8** (chosen) | Long compile times; macro errors hard for a beginner | Fine-grained signals, SSR + hydration, server functions, first-class Axum via cargo-leptos |
| Dioxus 0.7 | Smaller web SSR story | React-like API, hot-patching, same code on desktop and mobile |
| Yew 0.23 | Slower releases; weaker SSR | Familiar virtual DOM |
| Bevy-only UI | Poor text, editors and accessibility | One runtime |

## Decision
Use Leptos with Axum, built with cargo-leptos. UI in `crates/app`, server in `crates/server`.

## Consequences
- Good: one language and one type system from browser to server; server functions remove a hand-written API layer.
- Bad: Leptos-specific patterns to learn; compile times need sccache and a fast linker.

## How to revisit
Revisit if a desktop or mobile app becomes a goal (then Dioxus).
