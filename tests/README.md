# Integration tests

`tests/` covers the Laravel Rust HTTP interface and plan storage. The checks run in the Compose development environment recorded in [D1](../.worklog/README.md#d1-run-laravel-rust-with-compose-and-laravel-dev).

## Current coverage

- The page-route check in [`plan_links.rs`](plan_links.rs) opens `/plans/new` and `/plans/view` without a credential and asserts their Inertia components. The [browser walkthrough](../docs/02-plan-links/03-start-copy-and-revisit-in-the-browser.md#browser-acceptance) covers the subsequent bearer lookup, copying, private-window access, fragment changes, and retry.
- [`plan_storage.rs`](plan_storage.rs) exercises the [storage functions](../src/README.md#plan-storage) in PostgreSQL. It checks the issued token shape and stored digests, message order and isolation across two plans, missing-token results, and rollback when PostgreSQL rejects a message containing NUL. Run `docker compose exec app cargo test --locked --test plan_storage` for this slice.
- [`plan_links.rs`](plan_links.rs) exercises the [create and read endpoints](../src/README.md#http-contract) through the normal router. It creates two goals, reopens each using only its bearer header, repeats a read, and checks the exact transcript and row counts. It covers field validation, rejected JSON requests, missing and unknown credentials, generic storage failures, and cache headers. The read-failure check renames a table inside the isolated test transaction. Run `docker compose exec app cargo test --locked --test plan_links`.
- [`profile_storage.rs`](profile_storage.rs) checks ordered PostgreSQL round trips, plan isolation, empty skill lists, stale versions, and rollback after a failed child insert. Run `docker compose exec app cargo test --locked --test profile_storage`.
- [`profile_api.rs`](profile_api.rs) uses the normal bearer routes to verify catalog and custom names, duplicate and field validation, version conflicts, independent plans, generic failures, and cache headers. Run `docker compose exec app cargo test --locked --test profile_api`, then use the [browser acceptance table](../docs/03-skill-profile/03-confirm-and-edit-profiles-in-the-browser.md#browser-acceptance) for manual entry, editing, and review.
- [`chat_intake.rs`](chat_intake.rs) runs the normal bearer routes and PostgreSQL transactions with Laravel’s outgoing HTTP fake at the Responses API boundary. It checks a clarification, malformed output and retry, duplicate and stale turn rejection, expired claims, plan isolation, assumptions, draft reopen, and profile confirmation. Run `docker compose exec app cargo test --locked --test chat_intake`. Use the [intake walkthrough](../docs/04-chat-intake.md#verify-in-isolation) for a live exchange and review the reply for meaning.
- [`api.rs`](api.rs) checks that `GET /api/version` returns HTTP 200 and the framework version in JSON.
- [`workspace.rs`](workspace.rs) checks that `GET /` renders `Workspace`. [`welcome.rs`](welcome.rs) checks that `GET /setup` renders `Welcome`. Both send the Inertia request header and assert HTTP 200 and the exact component name. The [frontend contract](../resources/README.md#working-rules) covers keyboard goal selection, reload, and the connection retry.
- [`src/testing.rs`](../src/testing.rs) builds from the application's normal configuration and calls `refresh_database()`. It uses memory for cache and sessions, executes queued jobs synchronously, and substitutes local logging or discard behavior for external notifications and broadcasting.

## Working rules

- Use the existing `#[laravel::test]` harness for integration coverage. Keep assertions focused on responses or persisted behavior and use synthetic fixtures. Put shared test configuration in [`src/testing.rs`](../src/testing.rs).
- Run `docker compose exec app cargo test --locked` with the [local stack running](../README.md#local-development). When changing a contract, verify the matching implementation and update its coverage as needed.
- Verify database readiness through `/api/readyz` and frontend rendering in the browser when changing setup. A successful welcome route test verifies the HTTP response.
