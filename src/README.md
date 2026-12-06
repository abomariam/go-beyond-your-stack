# Rust application

`src/` owns Laravel Rust startup, request handling, application configuration, and models. The initial scaffold uses Laravel Rust with Inertia and PostgreSQL. The stack choice and explicit migration workflow are recorded in [D1](../.worklog/README.md#d1-run-laravel-rust-with-compose-and-laravel-dev).

## Entry points

- [`main.rs`](main.rs) runs the application configured by [`app.rs`](app.rs). That builder registers route groups, middleware, migrations, and the session-backed `User` model. The [test builder](testing.rs) starts from the same configuration.
- [`routes/web.rs`](routes/web.rs) maps `/` to the [workspace handler](http/handlers/workspace.rs) and `/setup` to the [welcome handler](http/handlers/welcome.rs). Both render pages with the shared Inertia props. Web middleware shares the app name and session status and selects the `Error` component for Inertia errors.
- [`routes/api.rs`](routes/api.rs) owns the JSON endpoints under `/api`. [`config/database.rs`](config/database.rs) takes the default connection from the environment used by Compose.

## HTTP contract

| Endpoint | Current behavior |
|---|---|
| `GET /` | Renders the Inertia `Workspace` component. The scripted goal selection happens in React. |
| `GET /setup` | Renders the Inertia `Welcome` component, which checks database readiness. |
| `GET /up` | Laravel's app boot probe. |
| `GET /api/version` | Returns the Laravel Rust version under the `laravel` key. |
| `GET /api/readyz` | Queries the migrated `users` table with a three-second timeout. A successful query returns HTTP 200 and `{"status":"ready"}`, including when the table is empty. An error or timeout returns HTTP 503 and `{"status":"unavailable"}`. |

## Working rules

- Keep browser routes in the web group and stateless JSON routes in the API group. Preserve the distinct boot and database readiness checks. Keep database errors and connection details out of readiness responses.
- Coordinate Inertia component names and props with the [frontend contract](../resources/README.md). Coordinate model fields with the [database contract](../database/README.md).
- Use [the test contract](../tests/README.md) when changing routes or bootstrap behavior.
