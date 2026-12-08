# Rust application

The Laravel Rust application serves Inertia pages and a same-origin JSON API. [`app.rs`](app.rs) registers routes, middleware, and migrations. [`testing.rs`](testing.rs) configures the test application. See the [browser](../resources/README.md), [database](../database/README.md), and [test](../tests/README.md) contracts.

## Plan and coaching services

- [`plans.rs`](plans.rs) creates a plan, opening message, and ready chat turn in one transaction. It returns the plan ID. Its index query reads goal titles, saved progress, and the next available exercise in one PostgreSQL statement. See [D21](../.worklog/README.md#d21-read-all-saved-plans-from-postgresql). The plan row lock serializes snapshot reads, turn claims, tool commits, and progress writes.
- [`coaching/`](coaching/README.md) runs one Rig agent for the whole conversation. It calls an initial or update tool automatically and explains the committed result. The workspace reads the transcript, chat status, profile and path under the plan lock. Gap analysis is read by the coaching flow. A monotonic snapshot version lets the browser discard older poll responses.
- [`profiles.rs`](profiles.rs) loads and saves validated profile facts and ordered skills. [`gaps/`](gaps/README.md) validates planner requirements with the skill catalog and available evidence.
- [`learning_paths/`](learning_paths/README.md) validates and persists exercises and manages progress. A path with no exercises is saved when a goal is covered.

## HTTP contract

| Endpoint | Behavior |
|---|---|
| `GET /`, `GET /setup`, `GET /plans/new`, `GET /plans/{planId}` | Render the matching Inertia pages. The plan page receives its plan ID as an Inertia prop. |
| `GET /up`, `GET /api/version`, `GET /api/readyz` | Return framework health, version, and database readiness. |
| `GET /api/plans` | Returns `{plans}` with every saved plan, newest first. Each row includes `id`, `planUrl`, `goal: {title,createdAt}` and `path` with counts, remaining minutes, and the next available exercise. The opening message supplies the title until a profile is saved. |
| `POST /api/plans` | Accepts `{openingMessage}`. Returns HTTP 201 with `{planUrl}` pointing to `/plans/{planId}` and stores turn 1 as ready. Invalid input returns HTTP 422. |
| `GET /api/plans/{planId}` | Returns `{version,messages,chat,profile,path}`. Profile and path are nullable until the first tool commits. `chat` contains `turn` and `status` (`ready`, `working`, `idle`, or `failed`). Expired attempts appear as failed. |
| `POST /api/plans/{planId}/chat` | Accepts `{action:"start",turn}`, `{action:"message",turn,message}`, or `{action:"retry",turn}`. Start processes the saved opening message. A new message advances the turn. Retry processes the same turn. HTTP 200 returns the saved snapshot, including provider or tool failure status. HTTP 409 returns the snapshot for an ineligible or stale action. HTTP 422 indicates invalid input. |
| `PUT /api/plans/{planId}/path/progress` | Accepts `{taskId}` with a decimal string ID. Returns HTTP 200 for completion or replay. HTTP 409 includes `progressError` when the exercise is blocked. HTTP 404 indicates an unknown task for the addressed plan. |

The single-user app needs no authentication. All visitors can open plans and submit updates by ID. IDs are decimal strings in JSON and invalid or unknown IDs return HTTP 404 from the API. Plan API responses use `Cache-Control: no-store`. The chat route allows 90 seconds for a bounded run, including the structured planner call.
