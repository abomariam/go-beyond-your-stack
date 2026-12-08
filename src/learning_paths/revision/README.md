# Exercise revisions

[`mod.rs`](mod.rs) uses the request, latest confirmed profile and analysis, and saved path to draft a replacement. It copies the action and finish condition of retained tasks from storage, keeps their status, and validates gap coverage, dependencies, and the proposed session limit. New or split exercises start remaining.

[`storage.rs`](storage.rs) claims one preview per plan and records its profile, analysis, path, and progress versions. It makes provider calls after the chat changes have committed and outside the claim transaction. A proposed replacement becomes ready only if its base versions still match. Acceptance checks them again under the parent plan lock, archives the previous snapshot, retires removed tasks, and publishes exercises and prerequisite links together. Decline records the decision and keeps all saved exercises. Retry uses the original request with the latest available state.

Retired completed tasks appear in a separate carry-forward list. Other retired tasks and the older progress totals appear in read-only path history. See the [schema](../../../database/README.md#path-revisions), [browser contract](../../../resources/js/learning-paths/README.md), and [D14](../../../.worklog/README.md#d14-preview-exercise-revisions-after-saving-updated-analysis).

A failed attempt retains the learner request and leaves the current exercises available. Retry uses the latest progress even when a different tab recorded an outcome after the failure.
