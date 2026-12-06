# Integration tests

`tests/` covers the Laravel Rust app through its HTTP interface. The scaffold checks run in the Compose development environment recorded in [D1](../.worklog/README.md#d1-run-laravel-rust-with-compose-and-laravel-dev).

## Current coverage

- [`api.rs`](api.rs) checks that `GET /api/version` returns HTTP 200 and the framework version in JSON.
- [`workspace.rs`](workspace.rs) checks that `GET /` renders `Workspace`. [`welcome.rs`](welcome.rs) checks that `GET /setup` renders `Welcome`. Both send the Inertia request header and assert HTTP 200 and the exact component name. The [frontend contract](../resources/README.md#working-rules) covers keyboard goal selection, reload, and the connection retry.
- [`src/testing.rs`](../src/testing.rs) builds from the application's normal configuration and calls `refresh_database()`. It uses memory for cache and sessions, executes queued jobs synchronously, and substitutes local logging or discard behavior for external notifications and broadcasting.

## Working rules

- Use the existing `#[laravel::test]` harness for integration coverage. Keep assertions focused on responses or persisted behavior and use synthetic fixtures. Put shared test configuration in [`src/testing.rs`](../src/testing.rs).
- Run `docker compose exec app cargo test --locked` with the [local stack running](../README.md#local-development). When changing a contract, verify the matching implementation and update its coverage as needed.
- Verify database readiness through `/api/readyz` and frontend rendering in the browser when changing setup. A successful welcome route test verifies the HTTP response.
