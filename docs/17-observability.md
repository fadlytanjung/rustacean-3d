# 17 — Observability

> **Status:** request logs built (T001-04). Traces, metrics and alerts are not built; cost alerts
> arrive with spec 009.

## 1. Logs (structured, correlation IDs, what is never logged)
- `server` writes one line per request to stdout with `tracing` and tower-http's `TraceLayer`:
  method, path, status and latency. Cloud Run collects stdout.
- Never logged: query strings (they can carry OAuth codes or tokens), headers, cookies, bodies.
  The span records `uri().path()` only.
- Level from `RUST_LOG`, default `info` (docs/16 §4). Colours only when stdout is a terminal.
- Not built yet: JSON lines with a `severity` field for Cloud Logging, and correlation IDs.
## 2. Traces (one per request or job; spans per external call)
## 3. Metrics (latency, traffic, errors, saturation; cost)
## 4. Alerts
| Alert | Condition | Owner | Runbook |
|---|---|---|---|
