# ADR-001 — Architecture style: Modular monolith with hexagonal modules

**Status:** Proposed (chosen at `anycrew init`; confirm or change with `/crew-patterns`) · **Date:** 2026-12-02 · **Deciders:** Fadly

## Context
rustacean-3d: Interactive 3D web platform for learning the Rust Book, built in Rust

The forces that decide an architecture style (team size and horizon, change hot spots, integrations,
consistency needs, scale and cost, operations capacity) were not all known at init. This record
holds the initial choice so that specs do not start without one; `/crew-patterns` fills in the
forces and confirms or replaces it.

## Options considered
| Option | What it costs | What it gives |
|---|---|---|
| **Modular monolith with hexagonal modules** (chosen) | Watch for: Shared tables across modules; a 'common' module that becomes everything; adapters leaking SDK types into the domain. | A startup or mid-size team wants microservice discipline without the operations cost; integrations should be swappable and testable without infrastructure. |
| Alternatives | see `skills/crew-patterns/references/architecture-styles.md` | compared by `/crew-patterns` against the forces |

## Decision
One deployable; strict module boundaries (own tables, public API per module, no cross-module imports); inside each module a pure domain behind ports, adapters for I/O.

Avoid this style when: Modules need independent scaling or release today, or the product is a throwaway prototype with no logic worth protecting.

## Consequences
- Good: every spec's plan has a shape to follow; the layer rules in `docs/13-conventions.md` and
  `.agents/rules/10-architecture-boundaries.md` apply to it.
- Bad: chosen before the PRD; revisit when the forces are written down.
- Note: the one deployable is the `app` service. `runner` and `stt` are separate Cloud Run services only for isolation and cost caps (ADR-005, ADR-007, ADR-008); they hold no domain logic.

## How to revisit
Run `/crew-patterns` after `/crew-prd`. If the style changes, supersede this ADR with a new one.
