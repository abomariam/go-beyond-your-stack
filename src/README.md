# Rust application

`src/` owns Laravel Rust startup, request handling, application configuration, and models. The initial scaffold uses Laravel Rust with Inertia and PostgreSQL. The stack choice and explicit migration workflow are recorded in [D1](../.worklog/README.md#d1-run-laravel-rust-with-compose-and-laravel-dev).

## Entry points

- [`main.rs`](main.rs) runs the application configured by [`app.rs`](app.rs). That builder registers route groups, middleware, migrations, and the session-backed `User` model. The [test builder](testing.rs) starts from the same configuration.
- [`routes/web.rs`](routes/web.rs) maps `/` to the [workspace handler](http/handlers/workspace.rs) and `/setup` to the [welcome handler](http/handlers/welcome.rs). Both render pages with the shared Inertia props. Web middleware shares the app name and session status and selects the `Error` component for Inertia errors.
- [`routes/api.rs`](routes/api.rs) owns the JSON endpoints under `/api`. [`config/database.rs`](config/database.rs) takes the default connection from the environment used by Compose.

## Plan storage

[`plans.rs`](plans.rs) exposes `create_plan(opening_message)` and `load_messages(token)` to Rust callers. Creation takes the caller’s opening text, inserts the plan and learner message in one transaction, and returns the bearer token after commit. It uses an OS-seeded `rand::rngs::StdRng` to sample 43 alphanumeric characters and stores the lowercase hex SHA-256 digest.

Loading returns `Some(Vec<PlanMessage>)` in message ID order for a recognized token and `None` for a malformed or unknown token. Database errors propagate through `laravel::Result`. The resolved internal plan ID scopes the transcript query. See the [schema](../database/README.md#plan-storage) and [D4](../.worklog/README.md#d4-resolve-plan-links-by-token-digest).

## Chat intake

The [intake module](intake/README.md) owns the prompt, reply validation, persisted draft, and retry claims. The [OpenAI adapter](openai.rs) encapsulates structured Responses API requests and takes its credentials and model from `config::services::OpenAi`. Its default model is `gpt-6.2-sol`. The browser receives the validated intake state. Server warnings identify the rejection without quoting learner text. Local development can opt into logging response bodies with credential redaction. See [local setup](../README.md#local-development), [D6](../.worklog/README.md#d6-confirm-chat-intake-before-handing-off-to-planning), and [D10](../.worklog/README.md#d10-make-openai-response-logging-opt-in-for-local-debugging).

## Gap analysis

The [gap coach](gaps/README.md) handles chat once a profile has been confirmed. It answers questions, requests clarification, and validates analysis proposals from the existing OpenAI adapter. It binds the latest saved result to the source profile version. See the [database contract](../database/README.md#gap-chat-and-analysis), [browser contract](../resources/js/gaps/README.md), [D8](../.worklog/README.md#d8-drive-gap-analysis-from-learner-chat), and [D9](../.worklog/README.md#d9-verify-gap-evidence-and-bind-results-to-profile-versions).

## Learning paths

The [learning path module](learning_paths/README.md) generates the first exercise path from the saved analysis, checks coverage and dependencies, and assigns durable task IDs. Retry uses the current saved analysis and preserves an already-saved path. The module records one final outcome per eligible exercise, derives progress from saved status, and rejects writes to outdated paths. See [D11](../.worklog/README.md#d11-generate-the-first-path-automatically-and-retain-saved-exercises), [D12](../.worklog/README.md#d12-validate-dependencies-and-assign-task-identities-on-the-server), and [D13](../.worklog/README.md#d13-record-final-outcomes-only-on-the-current-path).

The [revision service](learning_paths/revision/README.md) prepares exercise changes after chat publishes any new profile and analysis. Acceptance checks the profile, analysis, path, and progress versions, then archives and replaces the exercises in one transaction. See [D14](../.worklog/README.md#d14-preview-exercise-revisions-after-saving-updated-analysis).

An OpenAI authentication error follows the normal provider failure path. The server logs the upstream HTTP status and the workspace receives the saved turn’s failure state. The chat route allows 60 seconds for coaching and a follow-up path or revision call. Each provider call has its own 25-second timeout. See [local rehearsal](../README.md#rehearse-provider-failure-locally) and [D15](../.worklog/README.md#d15-recover-from-a-real-openai-authentication-failure).

## Confirmed profiles

[`profiles.rs`](profiles.rs) uses the resolved internal plan ID to read a confirmed profile and its ordered skills in one query. A save compares the expected version, replaces the profile and skill list in one transaction, and returns the committed version. An unconfirmed plan returns no profile. See the [database contract](../database/README.md#confirmed-profiles) and [D5](../.worklog/README.md#d5-store-one-confirmed-profile-per-plan).

[`http/handlers/profiles.rs`](http/handlers/profiles.rs) validates the save payload and resolves unique case-insensitive exact names through [the embedded skill catalog](skill_catalog.rs). It preserves custom names and rejects duplicate entries. Experience is optional text. An empty list requires one explicit state. `noPriorSkills` records that the learner has none, while `priorSkillsUnknown` records an intake opt-out or a later confirmation of that unknown.

## HTTP contract

| Endpoint | Current behavior |
|---|---|
| `GET /` | Renders the Inertia `Workspace` component. React lists goals using the [browser history contract](../resources/README.md#goal-history). |
| `GET /setup` | Renders the Inertia `Welcome` component, which checks database readiness. |
| `GET /plans/new` | Renders the Inertia `NewPlan` opening-message form. |
| `GET /plans/view` | Renders the Inertia `SavedPlan` shell with the public `skillCatalog` array of `{id,name}` entries. The browser reads the fragment and separately requests that plan’s transcript and profile. |
| `GET /up` | Laravel's app boot probe. |
| `GET /api/version` | Returns the Laravel Rust version under the `laravel` key. |
| `GET /api/readyz` | Queries the migrated `users` table with a three-second timeout. A successful query returns HTTP 200 and `{"status":"ready"}`, including when the table is empty. An error or timeout returns HTTP 503 and `{"status":"unavailable"}`. |
| `POST /api/plans` | Accepts a JSON object with a nonempty string `openingMessage`. Trims outer whitespace and preserves internal whitespace. Optional `startIntake: true` records the opening turn as ready. Returns HTTP 201 with `{"planUrl":"/plans/view#<token>"}`. An invalid goal returns HTTP 422 with `{"errors":{"openingMessage":"Enter a goal to start your plan."}}`. |
| `GET /api/plans/current` | Reads `Authorization: Bearer <token>` and returns HTTP 200 with ordered `messages` and `profile`. An unconfirmed chat-enabled plan includes `intake: {turn,status,draft}`. A confirmed plan may include `chat`, `analysis`, and `path`. The path includes `readOnly`, `progress: {completed,alreadyKnown,remaining}`, ordered tasks with `status` and `unmetPrerequisiteIds`, and `nextTaskId`. Task IDs are decimal strings. Missing, malformed, and unissued credentials return HTTP 404 with `{"message":"Plan not found."}`. |
| `GET /api/plans/current/summary` | Uses the same bearer header. Returns `goal: {title,createdAt,hasProfile}` and a nullable `path: {status,readOnly,progress,remainingMinutes,nextTask}`. `createdAt` is epoch milliseconds from the saved plan, and `nextTask` is the action of the saved path’s next available exercise or null. The dashboard uses this projection without loading the transcript or calling the provider. See [the browser contract](../resources/README.md#goal-history) and [D17](../.worklog/README.md#d17-give-saved-goals-a-progress-dashboard-and-share-the-app-theme). |
| `POST /api/plans/current/intake` | Uses the same bearer header. Accepts `{action:"start",turn}`, `{action:"answer",turn,message}`, or `{action:"retry",turn}`. Returns the saved snapshot. HTTP 200 includes the recorded attempt outcome, which may be `failed`. HTTP 409 returns the current snapshot when the requested turn or action is stale or the profile was already confirmed. Invalid input returns HTTP 422. |
| `POST /api/plans/current/chat` | Uses the same bearer header. Accepts `{action:"message",turn,message}` or `{action:"retry",turn}` for a confirmed profile. Send turn zero for the first message. A successful reply with a current analysis can start the first path. HTTP 200 returns the current snapshot with the recorded attempt outcomes. HTTP 409 returns the latest snapshot on a stale or ineligible action. Invalid input returns HTTP 422. |
| `POST /api/plans/current/path/retry` | Uses the same bearer header and an empty request body. Claims an initial exercise generation against the current saved analysis. Returns HTTP 200 with the saved snapshot, including a failed attempt if the result is invalid. Returns HTTP 409 with the snapshot when no current analysis exists, another attempt holds the current lease, or the path is already saved. |
| `PUT /api/plans/current/path/progress` | Uses the same bearer header and accepts `{taskId,outcome}`, with an ID string and either `completed` or `already_known`. HTTP 200 returns the saved snapshot for a new outcome or an identical replay on the current path. HTTP 409 returns the snapshot and `progressError` for a blocked task, a conflicting outcome, or an outdated path. An unknown exercise in the addressed plan returns HTTP 404. Invalid input returns HTTP 422. |
| `POST /api/plans/current/path/revision` | Uses the same bearer header and accepts `{proposalId,action}`, with an ID string and `accept`, `decline`, or `retry`. HTTP 200 returns the saved snapshot. HTTP 409 returns the snapshot when the preview is stale, superseded, or ineligible for that action. Invalid input returns HTTP 422. |
| `PUT /api/plans/current/profile` | Uses the same bearer header. Accepts `expectedVersion`, `goal`, optional `experience`, `noPriorSkills`, optional `priorSkillsUnknown`, and ordered `skills`. Send a null version on first confirmation and the saved version when editing. Returns HTTP 200 with the committed `profile`, HTTP 422 with keyed `errors`, or HTTP 409 if the submitted version references an outdated snapshot. |

The [plan handlers](http/handlers/plans.rs) use the storage functions above. All plan API endpoints send `Cache-Control: no-store`, including on errors. A storage failure returns HTTP 500 with `{"message":"Plan storage is unavailable."}`. The [plan tests](../tests/README.md#current-coverage) check both Inertia pages and the bearer API. The [profile API examples](../docs/03-skill-profile/02-expose-profile-api-and-catalog.md#http-contract) give the complete payload and response shapes. The [browser contract](../resources/README.md) covers creating, copying, and reopening a plan.

The confirmed chat snapshot includes `chat: {turn,status}` and `analysis: {profileVersion,revision,goal,requirements}` when saved. The path includes its generation `status`, `revision`, `paceMinutes`, source `analysisRevision`, source `profileVersion`, and saved `goal`. Revisions add `revision: {id,status,request,preview}`, optional `pathHistory` snapshots, and optional `carriedCompleted` for retired completed exercises.

## Working rules

- Keep browser routes in the web group and stateless JSON routes in the API group. Preserve the distinct boot and database readiness checks. Keep database errors and connection details out of readiness responses.
- Coordinate Inertia component names and props with the [frontend contract](../resources/README.md). Coordinate model fields with the [database contract](../database/README.md).
- Use [the test contract](../tests/README.md) when changing routes or bootstrap behavior.
