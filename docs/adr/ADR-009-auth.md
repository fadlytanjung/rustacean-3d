# ADR-009 — Auth: GitHub OAuth with an encrypted cookie

**Status:** Proposed · **Date:** 2026-12-02 · **Deciders:** Fadly

## Context
Learners are developers with GitHub accounts. Avoid a session store (Firestore cost, cleanup).

## Options considered
| Option | What it costs | What it gives |
|---|---|---|
| **GitHub OAuth (oauth2 crate) + axum-extra PrivateCookieJar** (chosen) | Sign-out cannot revoke a stolen cookie before expiry | No passwords, no session table, all Rust |
| Firebase Authentication | JS SDK on the client | More providers, free tier |
| axum-login + Firestore session store | Must write the store; reads per request | Server-side revocation |

## Decision
GitHub OAuth authorization-code flow with PKCE and state. The cookie holds user id and expiry (7 days), encrypted with `COOKIE_KEY` from Secret Manager; `Secure`, `HttpOnly`, `SameSite=Lax`.

## Consequences
- Good: zero storage cost; simple.
- Bad: revocation only by rotating `COOKIE_KEY` (signs everyone out).

## How to revisit
Revisit if other sign-in providers are needed (Firebase Auth).
