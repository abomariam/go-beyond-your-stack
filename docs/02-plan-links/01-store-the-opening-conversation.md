# 1. Store the opening conversation

**Review outcome.** Given a synthetic opening message, a Rust integration test receives a new token and reads back exactly one learner message. If the message insert fails, PostgreSQL also rolls back the plan insert. Start with the migrated scaffold described in the [database contract](../../database/README.md).

## Files and responsibilities

| Planned file | Responsibility |
|---|---|
| `database/migrations/2026_12_07_000000_create_plans_and_messages.rs` | Follow the existing `migrate(tx: &mut AnyTransaction<'_>)` convention. Create the parent table first, followed by the message table, foreign key, and transcript index. The existing migration macro in `src/app.rs` discovers the file. |
| `src/plans.rs`, `src/lib.rs` | Export a small `plans` module with `create_plan(opening_message: &str)` and `load_messages(token: &str)`. The first returns the issued token on success. The second returns a result containing either an ordered list of `PlanMessage { role, body }` or an explicit missing-plan outcome. Database failures propagate separately. |
| `Cargo.toml`, `Cargo.lock` | Use Laravel Rust 0.2.0 for database access and migrations. Use the already-resolved `rand` 0.10.4, `sha2` 0.11.3, and `hex` 0.4.3 as direct dependencies for token generation, digest calculation, and encoding. |
| `tests/plan_storage.rs` | Call the real storage functions from the existing `#[laravel::test]` harness. Use its refreshed PostgreSQL database and synthetic goals. |

## Schema and query contract

| Table | Required columns | Keys and access pattern |
|---|---|---|
| `plans` | Generated bigint `id`, `token_digest VARCHAR(64) NOT NULL`, `created_at` timestamp with a current-time default | Primary key on `id`, unique constraint on `token_digest`. Look up a plan by the SHA-256 digest of its bearer token. |
| `plan_messages` | Generated bigint `id`, bigint `plan_id NOT NULL`, `role VARCHAR(32) NOT NULL`, `body TEXT NOT NULL`, `created_at` timestamp with a current-time default | Primary key on `id`, foreign key from `plan_id` to `plans.id`, index on `(plan_id, id)`. Read messages in ascending ID order within one plan. |

The opening goal lives in the first message’s `body`. The create operation assigns `role = 'learner'`. Each call creates an independent plan, including when the same learner submits the same text twice intentionally.

1. Generate 43 case-sensitive ASCII letters or digits with `Alphanumeric.sample_string` and `StdRng::try_from_rng(&mut SysRng)`. Laravel Rust 0.2.0 keeps its fallible random-string helper internal. Derive the 64 lowercase hex characters with `hex::encode(Sha256::digest(token.as_bytes()))`. Keep the raw value in memory until the caller receives it. Return an error if randomness is unavailable.
2. Use Laravel’s database transaction and bound parameters for both writes. A conflict on the digest must never attach a message to the existing plan. Return the newly issued token only after the transaction commits.

   ```sql
   INSERT INTO plans (token_digest) VALUES ($1) RETURNING id;
   INSERT INTO plan_messages (plan_id, role, body) VALUES ($1, 'learner', $2);
   ```

   The second statement binds the ID returned by the first and the validated opening text. Database-generated timestamps let both writes use the same schema defaults.

3. For a read, validate the token length and ASCII alphabet, derive the same digest, and resolve the internal ID. If the first query finds no row, return the missing-plan outcome immediately. Pass the database-resolved ID into the second query.

   ```sql
   SELECT id FROM plans WHERE token_digest = $1;
   SELECT role, body FROM plan_messages WHERE plan_id = $1 ORDER BY id ASC;
   ```

## Review the change

- Create “Learn FastAPI” and “Build a CLI.” Check distinct tokens, two plan rows, and one learner message per plan. Compute a digest from an issued token and assert it equals the stored value. Keep assertion failure output free of raw tokens.
- Read both plans separately. Seed an additional synthetic message on one plan to verify ordering and filtering. A newly generated, unissued token yields the missing-plan outcome.
- Exercise rollback through `create_plan` by passing a test-only string containing a NUL character, which PostgreSQL cannot store in a `text` column. Verify the call fails and both table counts match their pre-call values. This checks the actual two-write boundary.
- Rebuild the Compose app image after updating the Cargo manifests, since Compose mounts the source directories and bakes the manifests into the image. Run `docker compose run --build --rm app laravel migrate`, `docker compose up -d --build`, `docker compose exec app laravel migrate:status`, and `docker compose exec app cargo test --locked --test plan_storage`. See the [local setup](../../README.md#local-development).
- Update the [Rust](../../src/README.md), [database](../../database/README.md), and [test](../../tests/README.md) contracts with the verified behavior. At first implementation, record the fragment-link and digest choice under the next decision ID in the [work log](../../.worklog/README.md). Carry that ID into the applicable commit trailers.
