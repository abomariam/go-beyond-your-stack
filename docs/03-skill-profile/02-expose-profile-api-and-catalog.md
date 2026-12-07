# 2. Expose the profile API and skill catalog

**Review outcome.** A client with a plan's bearer token can read a transcript with its current profile, confirm it, and reopen the exact saved response. The API recognizes catalog skills, accepts custom skills, and distinguishes bad input, missing plans, conflicts, and storage failures. Review this task through the normal router with the schema from [task 1](01-store-confirmed-profiles.md).

## Files and responsibilities

| Planned file | Responsibility |
|---|---|
| `src/skill_catalog.rs`, `src/lib.rs` | Add a `skill_catalog` module with `CatalogSkill` and the catalog lookup functions. Embed the existing root `skills.json` with `include_str!`, parse it once with `serde_json` and `std::sync::LazyLock`, and expose IDs and names to the saved-plan page. The source file also includes `parent_id`. Skill identity in this task uses the entry itself. |
| `src/plans.rs` | Extract `resolve_plan_id(token)` from the existing transcript lookup and share plan-ID-based message loading with the current handler. Keep the existing `load_messages(token)` behavior for its Rust callers. |
| `src/http/handlers/profiles.rs`, `src/http/handlers/mod.rs` | Add `profiles::save`. Resolve the bearer credential, validate JSON into `ProfileInput`, then call the storage service. Keep SQL in the storage modules. |
| `src/http/handlers/plans.rs` | Extend `plans::current` with the profile and pass `skillCatalog` to the existing `SavedPlan` Inertia shell. This prop contains the public starter catalog as an array of `{ id, name }` entries. Saved profile data comes from the bearer API. |
| `src/routes/api.rs` | Register `PUT /plans/current/profile` inside the existing `no_store` group. The Laravel API group adds the `/api` prefix. |
| `tests/plan_links.rs`, `tests/profile_api.rs` | Update transcript assertions to include `profile: null` and check the `SavedPlan` catalog prop. Add an integration test file for manual confirmations, edits, validation, and failures through the bearer routes. |

Use Laravel Rust's existing `Request`, `Json`, `StatusCode`, and Inertia rendering. Use the existing `serde` and `serde_json` dependencies for the catalog and the camel-case JSON contract. Rust type names use the normal enum and struct conventions. The browser receives the same available skill IDs the server validates.

## HTTP contract

| Request or outcome | Status and response |
|---|---|
| `GET /api/plans/current` with a recognized bearer token | `200` with `{ "messages": [...], "profile": null }` for an unconfirmed plan. A confirmed plan carries the same profile object as a successful save. Transcript order remains ascending by message ID. |
| `PUT /api/plans/current/profile` with valid input and current version | `200` with `{ "profile": { ... } }` reflecting the committed row and normalized skill names. |
| Valid JSON with invalid profile fields | `422` with `{ "errors": { "goal": "Enter a goal for this plan." } }` or the applicable named fields. |
| Well-formed request with absent, malformed, or unissued bearer credential | `404` and `{ "message": "Plan not found." }`. |
| First-confirm submission for an existing profile, or edit with a version that differs from the stored version or has no matching row | `409` and `{ "message": "This profile changed. Load the latest profile before saving." }`. Use the existing current-plan GET to recover. |
| Database read or write fails | `500` and `{ "message": "Plan storage is unavailable." }`. |
| Malformed JSON or unsupported content type on PUT | Existing Laravel JSON extractor behavior, `400` or `415` respectively. |

Send `Cache-Control: no-store` on API success and error responses, including extractor rejections. Identify the plan from the authorization header and the existing digest resolver. The two handlers share bearer header parsing. The write uses Laravel's JSON body extractor. Reject attempts to supply a plan ID in place of authorization. Keep bearer values, learner text, and database error detail out of diagnostics. A successful write affects only the authenticated plan's profile tables.

### Example first confirmation

```json
{
  "expectedVersion": null,
  "goal": "Build my first FastAPI API.",
  "experience": "Three years building APIs.",
  "noPriorSkills": false,
  "skills": [
    { "name": "rest api", "catalogId": null, "level": "intermediate" },
    { "name": "Laravel", "catalogId": 4, "level": "intermediate" }
  ]
}
```

```json
{
  "profile": {
    "version": 1,
    "goal": "Build my first FastAPI API.",
    "experience": "Three years building APIs.",
    "noPriorSkills": false,
    "skills": [
      { "name": "REST API", "catalogId": 377, "level": "intermediate" },
      { "name": "Laravel", "catalogId": 4, "level": "intermediate" }
    ]
  }
}
```

An edit sends the opened profile's `version` as `expectedVersion`. An explicitly empty starting skill set sends `noPriorSkills: true` and `skills: []`. Its response carries those values with an independently recorded `experience`, which is `null` when unknown.

## Validation and catalog rules

1. Require an object, an explicit `expectedVersion` of null or a positive integer representable by PostgreSQL `INTEGER`, a nonblank string `goal`, a boolean `noPriorSkills`, and a `skills` array. Trim outer whitespace from goal, experience, and skill names. Preserve internal whitespace, spelling, and line breaks in free text. Omitted, null, or blank experience becomes null. Report non-string experience and NUL characters in text as field errors.
2. Require either at least one skill or explicit confirmation of an empty list. Reject a payload with `noPriorSkills: true` and skill rows. Each row requires a nonblank name and one of `beginner`, `intermediate`, or `advanced`. Allow an omitted or null `catalogId` for typed names. Use array indices in field error keys, for example `skills.1.name` and `skills.1.level`. Use `skills` for a list-level error.
3. For a row with an explicitly selected ID, validate the ID and its case-insensitive exact name against the catalog. A typed name with one case-insensitive exact match receives that ID and catalog display name. A typed name without a unique exact match retains the trimmed learner text and a null ID. Search suggestions can be partial matches. A partial match alone supplies no ID.
4. Use the catalog ID to identify duplicates among recognized skills and the case-insensitive trimmed name for custom skills. Report a duplicate on the later row and reject the whole save. Keep distinct related entries separate, including entries that share a catalog parent.

## Review the change

- Assert the existing plan still opens before confirmation and that a successful write returns exactly the same profile as a subsequent current-plan GET. Reopen with a bearer-only client. Keep a second plan open and compare both its transcript and profile before and after writes to the first plan.
- Verify a typed lowercase `rest api`, a selected Laravel entry, SQL (`92`), custom Gleam with a null ID, and two distinct related skills. Cover duplicate catalog and custom entries, mismatched or unknown selected IDs, invalid levels, omitted and blank goals, and both inconsistent skill-list and checkbox combinations. Compare the stored profile after every rejected save.
- Send the same initial save twice and submit two edits based on the same version. Check that only the first valid save for each expected version applies. Check missing credentials, generic read and write storage errors, and cache headers for all documented outcomes. Use the existing synthetic bearer test conventions so assertion output carries no tokens.
- Run `docker compose exec app cargo test --locked --test profile_api` and `docker compose exec app cargo test --locked --test plan_links`. Update the [Rust HTTP contract](../../src/README.md#http-contract), [browser props contract](../../resources/README.md), and [test contract](../../tests/README.md) after implementing and verifying the interface.
