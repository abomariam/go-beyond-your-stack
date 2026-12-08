# Integration tests

Run `docker compose exec app cargo test --locked` in the [local development environment](../README.md#local-development). The Laravel Rust harness uses PostgreSQL with isolated test transactions. Synthetic provider replies exercise the real Rig Responses adapter.

- [`coaching.rs`](coaching.rs) exercises the plan chat route with a local Responses fixture, including clarification, creation, a conversational answer, exercise retention, and planning and final-reply failure recovery. Its profile correction waits 29 seconds for a planner proposal to cover responses beyond the former cutoff. It checks the tool continuation and retry wire requests, and that analysis stays out of browser snapshots.
- [`path_progress.rs`](path_progress.rs) verifies exercise completion, dependency eligibility, replay, isolation, and restored next exercise and summary.
- [`plan_links.rs`](plan_links.rs) and [`plan_storage.rs`](plan_storage.rs) verify plan creation, reopening by ID, the database-backed list, safe errors, and storage rollback.
- [`api.rs`](api.rs), [`workspace.rs`](workspace.rs), and [`welcome.rs`](welcome.rs) verify framework and page entry points.

For live-provider and browser checks, follow the [verification walkthrough](../docs/README.md#verify-the-workspace). See the [Rust contract](../src/README.md#http-contract) and [database contract](../database/README.md) for the current behavior.
