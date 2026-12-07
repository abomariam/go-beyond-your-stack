# 03 · Confirm the skill profile

**Outcome.** A learner can save a profile for any goal, inspect it, and correct it before requesting a path. The same form provides manual intake when chat is unavailable.

**Starting point.** Open a saved conversation from [02](02-plan-links.md) or insert one synthetic plan directly in the test database. Use manual input for every check.

## Implementation tasks

Review the tasks in order. Each has an independent verification point.

| Task | Result to review |
|---|---|
| [1. Store confirmed profiles](03-skill-profile/01-store-confirmed-profiles.md) | PostgreSQL round-trips one profile and its ordered skills per plan. A failed or stale edit preserves the previous profile. |
| [2. Expose the profile API and skill catalog](03-skill-profile/02-expose-profile-api-and-catalog.md) | A bearer client opens and confirms a profile, receives field-level validation, and can distinguish an edit conflict from a failed save. |
| [3. Confirm and edit profiles in the browser](03-skill-profile/03-confirm-and-edit-profiles-in-the-browser.md) | A learner manually enters a profile, sees it in review mode, cancels or saves an edit, and reopens the saved values from the plan link. |

The chosen storage and profile API are recorded in [D5](../.worklog/README.md#d5-store-one-confirmed-profile-per-plan). The milestone is complete when the browser acceptance checks pass using synthetic data and manual entry.

## Build

- Capture a free-text goal, relevant experience, and a list of skills with learner-confirmed levels. Offer understandable levels such as beginner, intermediate, and advanced. Allow a learner to explicitly start with no experience.
- Suggest catalog skills while accepting unfamiliar names and goals. Attach the catalog ID to a recognized skill and retain the learner's name for an unlisted skill. Keep unrelated skills distinct.
- Allow editing before confirmation. Persist the confirmed profile under its plan. Reopen in review mode with the exact saved values. Chat will populate the same draft fields in [04](04-chat-intake.md).

## Verify in isolation

| Input or action | Expected output |
|---|---|
| Enter intermediate REST API and Laravel, three years building APIs, and the goal “Build my first FastAPI API.” Confirm and reload. | The saved profile shows both levels, the experience, and the complete goal. |
| Change REST API to advanced, then cancel. Repeat and confirm. | Cancel preserves intermediate. Confirm saves advanced for this plan only. |
| Enter “Build a Gleam CLI that counts lines in a file” with intermediate SQL | The goal and SQL level round-trip without requiring a preset target. Adding Gleam as a beginner skill is also accepted even though it is outside the starter catalog. |
| Explicitly select no prior skills and enter a concrete goal | The profile saves as a beginner starting point. An omitted goal instead prompts for a goal and leaves the previous profile intact. |
