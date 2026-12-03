# 10 — API contract

> The machine-readable contract (`contracts/openapi.yaml`) is authoritative; this page explains it.

## 1. Conventions
- The UI talks to the server mostly through Leptos server functions (ADR-002). They are Rust
  functions shared by `app` and `server`, so their types are checked by the compiler and they are
  not listed in the OpenAPI file.
- `contracts/openapi.yaml` lists the plain HTTP endpoints: health checks now, and any endpoint
  called by something other than our own UI later.
- Auth, versioning, pagination, idempotency keys and time formats: decided by spec 006 (auth) and
  spec 004 (quiz and progress). Not decided yet.

## 2. Resources
| Resource | Endpoints | Notes |
|---|---|---|
| Health | `GET /health` | No auth. 200 with `text/plain` body `ok`. Spec 001, AC-001-2, test `server::tests::health_ok`. Never a path ending in `z`: Cloud Run reserves some of them |

## 3. Errors
Decided by spec 004, the first spec with an endpoint that can fail.

| Code | HTTP | When |
|---|---|---|

## 4. Limits
Over a cap, the service refuses with HTTP 429 instead of scaling cost (NFR-006). The caps and how
they are applied are decided by spec 009.
