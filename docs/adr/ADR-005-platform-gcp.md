# ADR-005 — Platform: one GCP project on Cloud Run, with cost caps

**Status:** Accepted · **Date:** 2026-12-02 · **Deciders:** Fadly

## Context
The builder already uses GCP and Cloud Run. Audience is at most 1,000 users; refusing requests under load is acceptable to avoid high cost.

## Options considered
| Option | What it costs | What it gives |
|---|---|---|
| **Cloud Run, one project, one environment** (chosen) | Cold starts after idle | Scale to zero, request billing, free tier, hard max-instance caps |
| GKE / Compute Engine | Always-on cost, ops work | Full control |
| Other clouds or a VPS | Second platform to operate | Possibly cheaper for always-on |

## Decision
Three Cloud Run services (`app`, `runner`, `stt`), Firestore, one public Cloud Storage bucket, Artifact Registry, Secret Manager, one region. Max instances 3 / 2 / 1. Budget alerts at USD 10 and 20; at USD 30 a function sets `runner` and `stt` ingress to internal. No Cloud CDN (needs a load balancer, about USD 18/month).

## Consequences
- Good: estimated USD 5 to 15 a month at 1,000 users; cost cannot run away.
- Bad: visitors over the cap see HTTP 429; no staging environment, so previews must be tagged revisions.

## Amendment 2026-12-03: an existing, shared project
The builder chose to deploy into the existing project `cloud-hack2skill` instead of creating a new
one. It already hosts other apps. Consequences:
- Our resources carry a `rustacean` prefix (`rustacean-app`, `rustacean-runner`, `rustacean-stt`,
  Artifact Registry repo `rustacean`) and the label `app=rustacean-3d`.
- Firestore uses a named database `rustacean-3d`; `(default)` belongs to another app.
- Budget alerts must filter on the label, not the project, or they count other apps' costs (spec 009).
- Anyone with access to the project can change our services; IAM is shared (docs/14, residual risk).
- Moving to a dedicated project later means a new registry, database and services, plus a data
  export; nothing in code names the project (it is `GCP_PROJECT`).

## How to revisit
Revisit if the audience goal rises above 1,000 users.
