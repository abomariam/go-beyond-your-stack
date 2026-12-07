# 1. Store confirmed profiles

**Review outcome.** A PostgreSQL integration test saves a profile for one existing plan and reads it back in skill-entry order. Another plan has an independent profile. A stale version or a failed skill write leaves the full previous profile intact. This task can be reviewed through Rust and PostgreSQL before the API or editor exists.

## Files and responsibilities

| Planned file | Responsibility |
|---|---|
| `database/migrations/2026_12_07_000001_create_plan_profiles.rs` | Add the profile and skill tables after the existing plans migration. Use `migrate(tx: &mut AnyTransaction<'_>)` and the existing discovery macro in `src/app.rs`. Use PostgreSQL DDL for constraints the Laravel schema builder cannot express. |
| `src/profiles.rs`, `src/lib.rs` | Add the `profiles` module. Define `SkillLevel`, `ProfileSkill`, `ProfileInput`, `ConfirmedProfile`, and `SaveProfileOutcome`. Expose `load_profile(plan_id)` and `save_profile(plan_id, expected_version, input)`. |
| `tests/profile_storage.rs` | Use `#[laravel::test]`, `src/testing.rs`, and synthetic plans to verify round trips, ordering, isolation, atomic writes, and stale versions against PostgreSQL. |

Use Laravel Rust 0.2.0 database transactions, bound `db::query!` calls, and typed row decoding. Use Rust structs and a `SkillLevel` enum with `Beginner`, `Intermediate`, and `Advanced` variants. Map the enum to lowercase strings in PostgreSQL. The service takes an already validated input. Task 2 converts HTTP input to this shape and resolves a bearer token to the internal plan ID.

## Schema

| Table | Columns and constraints |
|---|---|
| `plan_profiles` | `plan_id BIGINT PRIMARY KEY REFERENCES plans(id)`, `goal TEXT NOT NULL` with a nonblank check, `experience TEXT NULL`, and `version INTEGER NOT NULL CHECK (version > 0)`. A plan created before this migration starts with zero profile rows. |
| `plan_profile_skills` | `plan_id BIGINT NOT NULL REFERENCES plan_profiles(plan_id) ON DELETE CASCADE`, `position INTEGER NOT NULL CHECK (position >= 0)`, `catalog_id BIGINT NULL`, `name TEXT NOT NULL` with a nonblank check, and `level TEXT NOT NULL CHECK (level IN ('beginner', 'intermediate', 'advanced'))`. The primary key is `(plan_id, position)`, which also supports ordered reads. |

A missing profile row means confirmation has never happened. A confirmed profile with zero skill rows represents the explicit **No prior skills** choice. A null experience field means unknown. The nullable catalog ID points to the checked-in catalog file and custom skills carry their stored name. Keep the name and level readable from the profile tables even if the catalog changes later.

## Query and transaction contract

- `load_profile` returns `laravel::Result<Option<ConfirmedProfile>>`. Read the parent and ordered children in one SQL statement so a concurrent edit cannot produce mismatched header and skill versions. Decode the nullable child columns from the left join. A parent with no child yields a present profile with an empty skill list.

  ```sql
  SELECT p.goal, p.experience, p.version,
         s.position, s.catalog_id, s.name, s.level
  FROM plan_profiles AS p
  LEFT JOIN plan_profile_skills AS s ON s.plan_id = p.plan_id
  WHERE p.plan_id = $1
  ORDER BY s.position ASC;
  ```

- `save_profile` returns `laravel::Result<SaveProfileOutcome>` with `Saved(ConfirmedProfile)` or `Conflict`. For first confirmation, the expected version is absent. Insert version 1 using `ON CONFLICT (plan_id) DO NOTHING RETURNING version`. For an edit, condition the update on the version the client opened. A statement that returns zero rows results in a conflict before touching skills.

  ```sql
  INSERT INTO plan_profiles (plan_id, goal, experience, version)
  VALUES ($1, $2, $3, 1)
  ON CONFLICT (plan_id) DO NOTHING
  RETURNING version;

  UPDATE plan_profiles
  SET goal = $2, experience = $3, version = version + 1
  WHERE plan_id = $1 AND version = $4
  RETURNING version;
  ```

- In the same transaction, delete existing skills for that plan after a successful version check on edit. Insert the submitted skills using their zero-based input positions. Bind every value in both statements. Return the version and saved values only after commit. Any failed child insert rolls back the new header or the entire edit, including its version and earlier child rows. The parent insert or update serializes competing saves for the same plan.

  ```sql
  DELETE FROM plan_profile_skills WHERE plan_id = $1;

  INSERT INTO plan_profile_skills (plan_id, position, catalog_id, name, level)
  VALUES ($1, $2, $3, $4, $5);
  ```

## Review the change

1. Confirm a FastAPI profile with intermediate REST API (`377`) and Laravel (`4`), three years of API work, and a multiline goal. Assert the full values, input order, and version 1 after a fresh read. Edit the profile and verify version 2, the revised skill list, and an independent CLI plan's unchanged profile.
2. Load an existing plan before confirmation and expect no profile. Save an explicit empty skill list with unknown experience on a test plan and expect a present profile with `skills: []` and absent experience. Round-trip both SQL (`92`) and custom Gleam (null catalog ID) on the CLI plan.
3. Try a second first-confirm request and an edit with an earlier version. Expect conflicts and compare the whole profile after each attempt. Directly pass a NUL-containing name in the second skill to make PostgreSQL reject the write after the parent and first child were written. Check rollback for both a first confirmation and an edit.
4. Apply and check the migration with `docker compose run --rm app laravel migrate` and `docker compose exec app laravel migrate:status`. Run `docker compose exec app cargo test --locked --test profile_storage` and rerun `plan_storage`. Update the [database](../../database/README.md), [Rust](../../src/README.md), and [test](../../tests/README.md) contracts once the behavior is verified. Use the [local setup](../../README.md#local-development).
