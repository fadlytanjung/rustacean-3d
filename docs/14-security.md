# 14 — Security

> **Status:** template. Filled by `/crew-security` before spec 006 (auth), the first spec that holds
> user data. Spec 001 serves only a public page and `/healthz`, with no data and no auth.

## 1. Assets and actors
## 2. Trust boundaries
```mermaid
flowchart LR
  subgraph untrusted
    u["User / uploads / model output"]
  end
  subgraph trusted
    api["API"] --> db["Data"]
  end
  u --> api
```
## 3. Controls
| ID | Boundary | Control | Proven by (test) |
|---|---|---|---|
| C1 | | | |
## 4. Data protection
## 5. Dependencies and supply chain
## 6. Residual risks
| Risk | Accepted by | Date | Revisit |
|---|---|---|---|
