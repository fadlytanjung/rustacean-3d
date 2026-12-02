# 09 — Data model

Firestore (Native mode). Lesson content is **not** stored here: it ships in the image and the
Cloud Storage bucket, so lesson reads cost nothing.

## 1. Entities
| Entity | Owner / tenancy | ID scheme | Lifecycle states |
|---|---|---|---|
| User `users/{uid}` | The user | `gh_<github numeric id>` | active → deleted |
| Progress `users/{uid}/progress/{lessonId}` | The user | lesson id, e.g. `ch04-02-references` | seen → passed |
| Card `users/{uid}/cards/{questionId}` | The user | question id, e.g. `ch04-02.q3` | new → learning → review |
| Attempt `users/{uid}/attempts/{attemptId}` | The user | client UUID v7 (idempotent) | immutable |
| Usage `users/{uid}/usage/{yyyy-mm-dd}` | The user | date | counters per day |

Fields (all documents carry `schema: u32`):
- User: `github_login`, `created_at`, `settings { narration_speed, reduced_motion, voice_enabled }`.
- Progress: `seen_at`, `best_score`, `scene_done: bool`, `passed_at?`.
- Card (FSRS): `stability`, `difficulty`, `reps`, `lapses`, `last_review`, `due`.
- Attempt: `question_id`, `answer`, `correct`, `at`, `duration_ms`.
- Usage: `code_runs`, `voice_seconds`.

## 2. Diagram
```mermaid
erDiagram
  USER ||--o{ PROGRESS : has
  USER ||--o{ CARD : has
  USER ||--o{ ATTEMPT : makes
  USER ||--o{ USAGE : counts
```

## 3. State machines
| Entity | From | Event | To | Side effects |
|---|---|---|---|---|
| Progress | (none) | lesson opened | seen | write `seen_at` |
| Progress | seen | quiz score ≥ 70% | passed | write `passed_at`, `best_score` |
| Card | (none) | question answered wrong | learning | FSRS init, `due` set |
| Card | learning / review | review answered | review | FSRS update, `due` recomputed |
| User | active | user deletes account | deleted | delete all sub-collections |

## 4. Indexes and queries
- Review queue: `users/{uid}/cards where due <= now order by due limit 20` (automatic single-field index).
- Progress map: read all of `users/{uid}/progress` (at most ~100 docs).
- Expected load at 1,000 users: ~10k writes and ~30k reads per day, inside the free quota.

## 5. Versioning and migrations
Every stored record carries a schema version; breaking changes go expand → migrate → contract.
Migrations are `xtask migrate <name>` commands, idempotent, run by hand.

## 6. Retention and deletion
- Attempts older than 365 days are deleted by a monthly `xtask prune` run.
- Account deletion removes the user document and all sub-collections.
- No personal data beyond GitHub id and login.
