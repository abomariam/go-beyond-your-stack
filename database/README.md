# Database

`database/` owns the PostgreSQL schema and seed data. The setup applies migrations explicitly before starting `laravel dev`, as recorded in [D1](../.worklog/README.md#d1-run-laravel-rust-with-compose-and-laravel-dev).

## Structure and current schema

- [`migrations/`](migrations/) contains versioned Laravel Rust migrations. The starter migrations create users, database sessions, and the framework's cache and queue tables. [`src/app.rs`](../src/app.rs) registers them and [`build.rs`](../build.rs) watches the migration and schema directories for rebuilds.
- [`schema/`](schema/) is registered with Laravel for schema snapshots. It currently contains a placeholder.
- [`seeders/mod.rs`](seeders/mod.rs) defines the optional starter seeder for one synthetic user. It runs when explicitly requested.
- The project root's [`skills.json`](../skills.json) supplies catalog IDs and names for manual profile confirmation.

## Plan storage

The [plan migration](migrations/2026_12_07_000000_create_plans_and_messages.rs) creates two tables. Each has a generated bigint primary key and a database-generated `created_at` timestamp. The goal summary exposes the plan timestamp as epoch milliseconds and uses the current profile goal or the opening message as its title. See the [summary HTTP contract](../src/README.md#http-contract).

| Table | Lookup and stored values |
|---|---|
| `plans` | Unique `token_digest VARCHAR(64)` holds the lowercase hex SHA-256 digest used for link lookup. |
| `plan_messages` | `plan_id` references `plans.id`. The opening goal is the first row’s `body TEXT`, with `role VARCHAR(32)` set to `learner`. The composite index on `(plan_id, id)` supports reading one transcript in insertion order. |

The [Rust storage functions](../src/README.md#plan-storage) insert the parent and opening message in one transaction. The [storage tests](../tests/plan_storage.rs) exercise rollback and plan isolation. [D4](../.worklog/README.md#d4-resolve-plan-links-by-token-digest) records the link design.

## Confirmed profiles

The [profile migration](migrations/2026_12_07_000001_create_plan_profiles.rs) extends existing plans. A plan without a profile row is unconfirmed.

| Table | Lookup and stored values |
|---|---|
| `plan_profiles` | `plan_id` is the primary key and references `plans.id`. Stores the nonblank goal, nullable experience, positive version, and the `prior_skills_unknown` flag when a learner confirms an unknown starting point. |
| `plan_profile_skills` | The primary key `(plan_id, position)` preserves entry order. Each row belongs to one profile and stores the name, optional catalog ID, and one of the three allowed levels. A confirmed profile with zero rows represents unknown prior skills when the flag is set, and explicit **No prior skills** otherwise. |

The [Rust profile service](../src/README.md#confirmed-profiles) checks and updates the version before replacing skill rows. PostgreSQL commits the profile and its skills together. The catalog lives in the checked-in JSON, while a stored skill keeps its display name with or without a catalog ID. See [D5](../.worklog/README.md#d5-store-one-confirmed-profile-per-plan).

## Intake attempts

The [intake migration](migrations/2026_12_07_000002_create_plan_intakes.rs) adds `plan_intakes` for plans created with chat enabled and defaults earlier confirmed profiles’ unknown flag to false. Each intake row stores the current turn, attempt counter, status, lease deadline while working, and validated draft JSON when ready. Learner and assistant text share the ordered `plan_messages` transcript.

The [Rust intake service](../src/intake/README.md) uses the parent plan lock to serialize turn claims, reply writes, and profile confirmation. The provider call runs after the claim transaction commits. A finish transaction commits the assistant message and draft together if the lease and attempt still match. See [D7](../.worklog/README.md#d7-save-intake-turns-before-calling-the-provider).

## Gap chat and analysis

The [gap migration](migrations/2026_12_07_000003_create_gap_analysis.rs) adds two tables keyed by confirmed plan. `plan_gap_chats` tracks the first learner message after confirmation, latest turn, and expiring attempt. `plan_gap_analyses` stores one validated result per plan, with its original goal, source profile version, and stable requirement IDs. Its revision advances only when the result or profile version changes. Both phases of chat append text to `plan_messages`.

The [gap service](../src/gaps/README.md) commits a learner message before calling the provider. A valid reply, any profile correction, and the refreshed analysis commit together after the service checks the claim and profile version. Refresh failures leave the previous analysis row in place. See [D8](../.worklog/README.md#d8-drive-gap-analysis-from-learner-chat) and [D9](../.worklog/README.md#d9-verify-gap-evidence-and-bind-results-to-profile-versions).

## Learning paths

The [learning path migration](migrations/2026_12_07_000004_create_learning_paths.rs) adds the analysis revision and three path tables.

| Table | Stored values |
|---|---|
| `plan_learning_paths` | One row per plan. Stores the source analysis revision, source profile version, goal, and current generation claim or ready result. A ready row with zero tasks represents a covered goal. |
| `plan_learning_tasks` | Ordered task rows with database-generated IDs, the gap ID and the skill's display name at generation, action, finish condition, positive minute estimate, and current status. |
| `plan_learning_prerequisites` | Links tasks within the same plan. Composite foreign keys keep both ends scoped to that plan. |

The [learning path service](../src/learning_paths/README.md) publishes the ready row, exercises, and prerequisites in one transaction. The path keeps its original source revision after a later analysis. See [D11](../.worklog/README.md#d11-generate-the-first-path-automatically-and-retain-saved-exercises) and [D12](../.worklog/README.md#d12-validate-dependencies-and-assign-task-identities-on-the-server).

The [progress migration](migrations/2026_12_07_000005_add_learning_task_progress.rs) gives each existing and new task `remaining` status by default. The current path may record `completed` or `already_known` once per task. Both satisfy prerequisites. A profile or analysis change leaves the task rows and outcomes in place and makes the outdated path read-only. See [D13](../.worklog/README.md#d13-record-final-outcomes-only-on-the-current-path).

## Path revisions

The [revision migration](migrations/2026_12_08_000006_add_learning_path_revisions.rs) adds path and progress versions, a session limit, and retired task markers. `plan_path_proposals` stores the latest preview with the request, versions, and claim deadline. `plan_learning_history` stores an immutable snapshot for each replaced path. The active task position index covers only current exercises. Retired tasks preserve their outcomes, and history preserves their original prerequisite links.

The [revision service](../src/learning_paths/revision/README.md) writes the archive, active tasks, prerequisites, and new revision atomically. An unchanged retained task keeps its ID and status. See [D14](../.worklog/README.md#d14-preview-exercise-revisions-after-saving-updated-analysis).

## Working rules

- Extend an existing database with a new migration. Keep model fields and their migrations aligned, including nullability and unique constraints.
- Start with the [local run instructions](../README.md#local-development). Compose connects through `DATABASE_URL`, uses `db` as the database host, and stores data in `postgres_data`. Keep credentials in the local `.env`.
- After a schema change, run `docker compose run --rm app laravel migrate`. Check the applied migrations with `docker compose exec app laravel migrate:status` once the app is running. Keep seed data synthetic and coordinate setup changes with the [test contract](../tests/README.md).
