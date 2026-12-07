# 2. Create and resolve plan links

**Review outcome.** A fresh HTTP client can send a goal, receive a link, and use its token to read the saved conversation. Two links opened by the same client resolve to independent transcripts. Use the storage functions and migrated schema from [task 1](01-store-the-opening-conversation.md).

## Files and responsibilities

| Planned file | Responsibility |
|---|---|
| `src/routes/api.rs` | Before the API fallback, register `POST /plans` and `GET /plans/current`. The API group supplies the `/api` prefix. |
| `src/http/handlers/plans.rs`, `src/http/handlers/mod.rs` | Export `plans::store` for opening-message validation and creation, and `plans::current` for bearer lookup and transcript serialization. Keep database operations in `src/plans.rs`. |
| `tests/plan_links.rs` | Exercise both routes using the normal application, PostgreSQL, and `#[laravel::test]`. Reuse the test configuration in `src/testing.rs`. |

Use Laravel Rust’s `Request`, `Json`, and HTTP status types with the existing `serde` and `serde_json` packages. Use the same camel-case field names in both the JSON response and the TypeScript consumer in [task 3](03-start-copy-and-revisit-in-the-browser.md).

## HTTP contract

| Request | Response | Stored effect |
|---|---|---|
| `POST /api/plans` with `Content-Type: application/json` and `{"openingMessage":" Learn FastAPI "}` | `201` and `{"planUrl":"/plans/view#<token>"}`. The placeholder represents the token returned by this create call. | One plan and one learner message with body `Learn FastAPI`. |
| Same POST with an omitted, null, non-string, empty, or whitespace-only `openingMessage` in a JSON object | `422` and `{"errors":{"openingMessage":"Enter a goal to start your plan."}}`. | Database row counts stay at their original values. |
| `GET /api/plans/current` with `Authorization: Bearer <token>` | `200` and `{"messages":[{"role":"learner","body":"Learn FastAPI"}]}`, in stored transcript order. | Read only. |
| Same GET with an absent or malformed bearer credential, or a well-formed unissued token | `404` and `{"message":"Plan not found."}`. | Read only. |
| Either operation encounters a storage failure | `500` and a generic JSON error. A failed read remains distinguishable from a missing plan. | A failed creation transaction rolls back. |

- Validate the opening field before calling `create_plan`. Use Rust string trimming on the outside and preserve spelling, spaces, and newlines inside the message. Map all listed invalid-field cases to the documented field error, including type errors during deserialization.
- In `current`, read the token with `Request::bearer_token()`. Pass it to `load_messages`, which owns shape validation, digest lookup, and query scoping. The request needs only the authorization header. The response exposes the learner-visible `role` and `body` fields.
- Set `Cache-Control: no-store` on success and error responses from both endpoints. The raw token crosses the response boundary once, inside the relative `planUrl`. Keep it, the authorization header, and the learner’s text out of request diagnostics, SQL binding logs, and error bodies. The browser keeps the fragment out of the HTTP request path.

## Review the change

1. POST each invalid-field case. Assert the status and field error as well as the before/after counts of both tables. POST a valid message with outer whitespace and an internal line break. Confirm the transcript round-trips the trimmed text.
2. Create the two synthetic goals from the [milestone acceptance table](../02-plan-links.md#verify-in-isolation). Extract the tokens in test memory. Assert distinct links and validate their path, fragment length, and alphabet without printing live values. Make independent GET requests carrying only each bearer header. Compare each complete JSON response with its one expected learner message.
3. Repeat a successful GET, then try a missing header, wrong scheme, malformed token, and well-formed unknown token. Verify stable row counts, identical missing-plan responses, and the cache header on every outcome. Check that the transcript JSON exposes only the documented fields.
4. Run `docker compose exec app cargo test --locked --test plan_links`, then `docker compose exec app cargo test --locked`. Update the [Rust route table](../../src/README.md#http-contract) and [test contract](../../tests/README.md) with these endpoints and their assertions. The API review can finish before either React page exists.
