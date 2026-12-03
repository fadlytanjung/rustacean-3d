# 15 — Testing

> Tests prove the code does what the spec says. Evals measure how well models do their part. Tests
> gate merges; evals inform decisions.

## 1. Layers
| Layer | What | Runs | Gate? | Location |
|---|---|---|---|---|
| Unit | Pure functions and modules; Leptos components rendered to HTML with `to_html()` (first: `app::tests::app_renders_title_and_counter_at_zero`); Bevy systems run headless in an `App` with `MinimalPlugins` and only the resources they need, then queried; time is injected with `TimeUpdateStrategy::ManualDuration`, never the wall clock (`scenes::ownership::tests::test_ac001_5_*`) | every check command | ✔ | `#[cfg(test)] mod tests` next to the code |
| Integration | HTTP routes called in-process with `tower::ServiceExt::oneshot` on `server::router()`, no socket: `server::tests::health_ok`, `server::tests::root_serves_rendered_app_with_hydration_script` | every check command | ✔ | `#[cfg(test)]` in the crate, or `crates/<crate>/tests/` |
| Scenario / E2E | Browser flows | not chosen yet; decided by spec 003 | — | — |
| Contract | Routes match `contracts/openapi.yaml` | not built yet (gap in docs/20) | planned ✔ | — |
| Visual / a11y | Screens at agreed widths; accessibility checklist (NFR-003) | not chosen yet; decided by spec 003 | — | — |
| Evals | real models, on demand | see docs/06 | ✘ | — |

The check command is
`cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo nextest run --workspace`.
Tests run with [cargo-nextest](https://nexte.st/). nextest fails when a run finds no tests at all.

**Browser checks.** Until spec 003 picks an E2E tool, hydration is checked by hand or with a
throwaway headless-browser script, and the result is recorded with a date in the task (T001-04).

**Naming.** A test is named after the behaviour it proves (`health_ok`). Its acceptance criterion
ID is in the name (`test_ac001_2_…`) or in its doc comment (`/// AC-001-2: …`), so it can be traced
from docs/04.

**Coverage floors:** domain ≥ 90 %, services ≥ 80 % (floors, not goals). Not enforced yet: it needs
a coverage tool in the check command, which needs a plan note first (gap in docs/20).

## 2. Gates per change
| Gate | Command | Status |
|---|---|---|
| Format, lint, tests | the check command above | Built (T001-01, T001-02) |
| WASM size budget (under 8,000,000 B after wasm-opt and Brotli, NFR-001) | `cargo xtask build-scenes && cargo xtask size-check` | Built (T001-11); in CI job `wasm` (T001-14) |
| CI runs every gate on each pull request | `.github/workflows/ci.yml`: job `check` (the check command) and job `wasm` (browser clippy, `build-scenes`, `size-check`), docs/16 §3 | In progress (T001-14): written and checked locally, waits for its first pull-request run |

## 3. Ground truth and fixtures
- Synthetic data only, marked as such (constitution, `.agents/rules/40-security-and-data.md`).
- Every port gets an in-memory fake next to its trait; the first ports arrive in spec 004.
- No fixtures exist yet. Spec 001 tests use literal requests and expected responses taken from the
  acceptance criteria.

## 4. Evals
Only for model-backed steps; see [06 — Agent design](06-agent-design.md). Spec 001 has none.
