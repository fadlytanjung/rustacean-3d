# 06 — Agent design

> The model-backed parts of the product: where a model is used, where code decides, every call's
> contract, guardrails and evals. Rule: `.agents/rules/50-llm-features.md`.

> **Status:** template. Filled by `/crew-llm` when a spec adds a model call. Candidates: narration
> TTS (spec 002) and speech-to-text (spec 008). Spec 001 has no model calls.

## 1. Model / code boundary
| Step | Needs | Done by | Why |
|---|---|---|---|
| | judgement / correctness | model (tier) / code | |
## 2. Calls
| Call | Purpose | Inputs (untrusted marked) | Output schema | Tier | Temp | Timeout / retry / fallback | Cost per call |
|---|---|---|---|---|---|---|---|
## 3. Prompts
Prompts live in `crates/app/prompts/` with front matter `id`, `version`, `model`, `output_schema`.
## 4. Guardrails
- Untrusted content framing; tool permissions; output validation; grounding and citations.
## 5. Orchestration (if multi-agent)
```mermaid
flowchart TB
  a["step 1 (code)"] --> b["step 2 (model, fast)"] --> c["step 3 (code)"]
```
## 6. Evals
| Eval | Dataset | Scorer | Last result (date) |
|---|---|---|---|
## 7. Tracing and cost
