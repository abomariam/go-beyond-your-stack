# Database

`database/` owns the PostgreSQL schema and seed data. The setup applies migrations explicitly before starting `laravel dev`, as recorded in [D1](../.worklog/README.md#d1-run-laravel-rust-with-compose-and-laravel-dev).

## Structure and current schema

- [`migrations/`](migrations/) contains versioned Laravel Rust migrations. The starter migrations create users, database sessions, and the framework's cache and queue tables. [`src/app.rs`](../src/app.rs) registers them and [`build.rs`](../build.rs) watches the migration and schema directories for rebuilds.
- [`schema/`](schema/) is registered with Laravel for schema snapshots. It currently contains a placeholder.
- [`seeders/mod.rs`](seeders/mod.rs) defines the optional starter seeder for one synthetic user. It runs when explicitly requested.
- The project root's [`skills.json`](../skills.json) supplies the starter skill graph for future gap analysis.

## Plan storage

The [plan migration](migrations/2026_12_07_000000_create_plans_and_messages.rs) creates two tables. Each has a generated bigint primary key and a database-generated `created_at` timestamp.

| Table | Lookup and stored values |
|---|---|
| `plans` | Unique `token_digest VARCHAR(64)` holds the lowercase hex SHA-256 digest used for link lookup. |
| `plan_messages` | `plan_id` references `plans.id`. The opening goal is the first row’s `body TEXT`, with `role VARCHAR(32)` set to `learner`. The composite index on `(plan_id, id)` supports reading one transcript in insertion order. |

The [Rust storage functions](../src/README.md#plan-storage) insert the parent and opening message in one transaction. The [storage tests](../tests/plan_storage.rs) exercise rollback and plan isolation. [D4](../.worklog/README.md#d4-resolve-plan-links-by-token-digest) records the link design.

## Working rules

- Extend an existing database with a new migration. Keep model fields and their migrations aligned, including nullability and unique constraints.
- Start with the [local run instructions](../README.md#local-development). Compose connects through `DATABASE_URL`, uses `db` as the database host, and stores data in `postgres_data`. Keep credentials in the local `.env`.
- After a schema change, run `docker compose run --rm app laravel migrate`. Check the applied migrations with `docker compose exec app laravel migrate:status` once the app is running. Keep seed data synthetic and coordinate setup changes with the [test contract](../tests/README.md).
