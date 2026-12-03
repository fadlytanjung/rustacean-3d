# 04 — Requirements traceability

> One row per requirement. The spec-writer fills the spec column; the tester fills the test column;
> evidence is a report, a screenshot or a recorded run with a date.

| Requirement | Priority | Spec | Test(s) | Evidence |
|---|---|---|---|---|
| FR-001 | P0 | 003 | | |
| FR-002 | P0 | 001 (spike), 003 | | |
| FR-003 | P0 | 002, 003 | | |
| FR-004 | P0 | 004 (Playground), 005 (own runner) | | |
| FR-005 | P0 | 004 | | |
| FR-006 | P0 | 004 | | |
| FR-007 | P0 | 006 | | |
| FR-008 | P1 | 007 | | |
| FR-009 | P1 | 008 | | |
| FR-010 | P0 | 002 | | |
| FR-011 | P2 | later | | |
| FR-012 | P2 | later | | |
| NFR-001 | P0 | 001 | `xtask` `size::tests::*` (budget check); `cargo xtask size-check` | Size: WebGL2 2,802,037 B, WebGPU 2,326,839 B, 2026-12-03 (`02` §Spikes). Load time: interactive in 0.7–1.3 s at 60 fps on WebGPU and WebGL2, 2026-12-03 (`02` §Spikes, T001-13) |
| NFR-002 | P0 | 001, 003 | | |
| NFR-003 | P0 | 003 | | |
| NFR-004 | P0 | 005 | | |
| NFR-005 | P0 | 002 | | |
| NFR-006 | P0 | 001 (deploy), 009 (guardrails) | | |
| NFR-007 | P1 | 005, 008 | | |
