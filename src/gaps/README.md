# Gap coach

[`mod.rs`](mod.rs) uses the shared OpenAI Responses adapter to answer questions about a confirmed learning goal, clarify missing evidence, or propose goal requirements. A request to proceed with limited information permits a conservative evaluation. Explicit corrections can update the profile when the proposal cites the current learner message. The proposal sees the confirmed profile, up to 24 recent coaching messages, the previous analysis, and relevant catalog entries with taxonomy links.

Rust resolves catalog identities and gives each custom skill a deterministic key within the plan. Matching confirmed levels establish coverage. Below-target levels and cited evidence can support partial transfer. Evidence references must point to profile skills or quote the saved experience. A taxonomy link alone cannot establish a level. Equivalent duplicate proposals collapse; conflicting duplicates fail validation.

[`storage.rs`](storage.rs) claims and saves the learner’s turn before the provider call. Successful replies, profile edits, and gap results commit together when the attempt and source profile version still match. Status and transcript use the same read snapshot. The last valid result stays readable during a failed refresh. Reopening the link reads the saved state without sending a new request.

See the [database](../../database/README.md#gap-chat-and-analysis), [browser](../../resources/js/gaps/README.md), and [test](../../tests/README.md#current-coverage) contracts. [D8](../../.worklog/README.md#d8-drive-gap-analysis-from-learner-chat) and [D9](../../.worklog/README.md#d9-verify-gap-evidence-and-bind-results-to-profile-versions) record the implemented choices.
