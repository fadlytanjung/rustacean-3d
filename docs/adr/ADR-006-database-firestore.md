# ADR-006 — Database: Firestore (Native mode)

**Status:** Accepted · **Date:** 2026-12-02 · **Deciders:** Fadly

## Context
Data is small and per-user (progress, cards, attempts). It must be cheap, serverless and on GCP. Cloud Run's file system is not persistent.

## Options considered
| Option | What it costs | What it gives |
|---|---|---|
| **Firestore Native via the `firestore` crate** (chosen) | No SQL learning; community Rust client (no official one yet) | Free daily quota fits 1,000 users; serverless; scales to zero |
| SQLite + Litestream to Cloud Storage, one instance | Pins `app` to max 1 instance | Free, sqlx compile-time SQL |
| Cloud SQL Postgres | No free tier; about USD 10/month minimum | SQL, sqlx |

## Decision
Firestore Native mode, one database, same region as Cloud Run. Accessed only through the `ProgressStore` port; the Firestore adapter uses the `firestore` crate. Model in `docs/09`.

## Consequences
- Good: near-zero cost; no server to run.
- Bad: no joins or ad-hoc SQL; client crate is community-maintained, so it stays behind a port.

## How to revisit
If the `firestore` crate stalls, replace the adapter with the REST API through `reqwest`; the port keeps the rest unchanged.
