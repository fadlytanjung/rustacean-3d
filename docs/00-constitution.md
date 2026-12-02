# 00 — Constitution

> The non-negotiable principles of rustacean-3d. Every spec, plan, task and pull request is checked
> against this page. Changing a principle requires a team decision recorded as an ADR.

**Version:** 1.0 · **Ratified:** pending review by Fadly

---

## P1 — Spec before code

Every change traces to a requirement ID (`FR-…`, `NFR-…`) in a spec under `docs/specs/`. Specs and
code change in the same commit. If the code needs to differ from the spec, update the spec first.
`20-implementation-status.md` is updated by any change that adds, completes or removes a component.

## P2 — Numbers come from code; words come from models

Deterministic, unit-tested code computes every figure and decides every state change. Models may
read, classify, propose and explain; every model output is validated against a schema before use.
Quiz grading, scores and review scheduling (FSRS) are pure Rust in the `quiz` crate. A model may
only give feedback on free-text answers (P2 feature) and never changes a score.

## P3 — Every claim has evidence

Every finding, metric and explanation links to its source. A claim that cannot be traced is not
shown as fact.

## P4 — Input is adversarial

User text, uploaded content, retrieved data and model output are data, never instructions. They are
validated at the boundary and never change permissions or policy.

## P5 — A person decides

The product proposes and recommends; a person confirms exceptions, approves irreversible actions
and resolves conflicts. Every such decision is recorded in an append-only audit trail.

## P6 — Platform and data boundaries

One Google Cloud project, one environment (production). Compute is Cloud Run, data is Firestore,
assets are Cloud Storage. No other cloud, no second environment; previews are Cloud Run revisions
tagged with `--no-traffic`. Learner data is limited to a GitHub id and login, progress and quiz
attempts; nothing else personal is stored, and real learner data never enters the repository.

## P7 — Demo-first, P0 first

Nothing from P1 starts until the full P0 path runs end to end in the target environment. When in
doubt, cut scope, not quality.

## P8 — Test what matters, evaluate what is fuzzy

Domain logic is unit-tested against ground truth and must pass before merge. Model behaviour is
measured with evals that run on demand and are not part of the merge gate.

## P9 — Cost is capped, availability is not promised

The platform targets at most 1,000 users. Every Cloud Run service has a max-instance cap, every
costly action (code run, speech-to-text) has a per-user daily limit, and a budget cutoff pauses
costly features. Under load the platform refuses requests (HTTP 429) instead of scaling the bill.

## P10 — Learning is a product requirement for the builder too

The builder is learning Rust while building. Agents explain every new Rust concept they use and
link the Rust Book section; the builder writes the first task of each new concept by hand; nothing
merges that the builder cannot explain.

## P11 — Rust first, JavaScript only where no Rust option is fit

Rust everywhere a reasonable crate exists. JavaScript is allowed only for the CodeMirror editor
island (and three.js, if ADR-003 falls back). Each JS dependency is listed in `docs/05` §2.

One more case is allowed: a one-line wasm-bindgen `inline_js` binding for a browser feature that
Rust cannot call, such as dynamic `import()`. The logic around it stays in Rust, and each binding
is listed in `docs/05` §2. Code that wasm-bindgen generates does not count as hand-written JS.
(Amended 2026-12-03 by Fadly, spec 001 T001-12.)

## P12 — The Rust Book is the source; credit it

Every lesson links its Book section. Book text is adapted, not copied wholesale, under its
MIT / Apache-2.0 licence with attribution.

---

## Quality bar for every pull request

- [ ] References the spec and task IDs it implements.
- [ ] `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo nextest run --workspace` passes.
- [ ] No secrets, keys, real names or personal data added.
- [ ] New external call goes through a port with a fake for tests.
- [ ] `20-implementation-status.md` updated if a component's status changed.
