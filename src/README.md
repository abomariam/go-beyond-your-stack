# Rust application

The Laravel Rust application serves Inertia pages and a same-origin JSON API. [`app.rs`](app.rs) registers routes, middleware, and migrations. [`testing.rs`](testing.rs) configures the test application. See the [browser](../resources/README.md), [database](../database/README.md), and [test](../tests/README.md) contracts.

## Plan and coaching services

- [`plans.rs`](plans.rs) creates a plan, opening message, and ready chat turn in one transaction. It issues a random bearer token and stores its SHA-256 digest. The plan row lock serializes snapshot reads, turn claims, tool commits, and progress writes.
- [`coaching/`](coaching/README.md) runs one Rig agent for the whole conversation. It calls an initial or update tool automatically and explains the committed result. The workspace reads the transcript, chat status, profile and path under the plan lock. Gap analysis is read by the coaching flow. A monotonic snapshot version lets the browser discard older poll responses.
- [`profiles.rs`](profiles.rs) loads and saves validated profile facts and ordered skills. [`gaps/`](gaps/README.md) validates planner requirements with the skill catalog and available evidence.
- [`learning_paths/`](learning_paths/README.md) validates and persists exercises and manages progress. A path with no exercises is saved when a goal is covered.

## HTTP contract

| Endpoint | Behavior |
|---|---|
| `GET /`, `GET /setup`, `GET /plans/new`, `GET /plans/view` | Render the matching Inertia pages. The plan page resolves its fragment through the bearer API. |
| `GET /up`, `GET /api/version`, `GET /api/readyz` | Return framework health, version, and database readiness. |
| `POST /api/plans` | Accepts `{openingMessage}`. Returns HTTP 201 with `{planUrl}` and stores turn 1 as ready. Invalid input returns HTTP 422. |
| `GET /api/plans/current` | Returns `{version,messages,chat,profile,path}`. Profile and path are nullable until the first tool commits. `chat` contains `turn` and `status` (`ready`, `working`, `idle`, or `failed`). Expired attempts appear as failed. |
| `POST /api/plans/current/chat` | Accepts `{action:"start",turn}`, `{action:"message",turn,message}`, or `{action:"retry",turn}`. Start processes the saved opening message. A new message advances the turn. Retry processes the same turn. HTTP 200 returns the saved snapshot, including provider or tool failure status. HTTP 409 returns the snapshot for an ineligible or stale action. HTTP 422 indicates invalid input. |
| `GET /api/plans/current/summary` | Returns the goal title and creation time plus an optional path summary with progress counts, estimated remaining time, and next exercise. |
| `PUT /api/plans/current/path/progress` | Accepts `{taskId}` with a decimal string ID. Returns HTTP 200 for completion or replay. HTTP 409 includes `progressError` when the exercise is blocked. HTTP 404 indicates an unknown task for the addressed plan. |

Current-plan endpoints use `Authorization: Bearer <token>` and return HTTP 404 for a missing or invalid token. Plan API responses use `Cache-Control: no-store`. The chat route allows 90 seconds for a bounded run, including the structured planner call.
