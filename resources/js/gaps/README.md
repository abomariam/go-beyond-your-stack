# Gap analysis UI

[`GapSummary.tsx`](GapSummary.tsx) renders the saved result under **Why this path?**. Each requirement shows its target level, confirmed profile evidence, explanation, and a practice outcome when work remains. A fully covered goal explains why there are zero gaps. The section flags results from an older profile version.

The [shared conversation](../intake/IntakeChat.tsx) sends post-confirmation messages to the [gap API](../../../src/README.md#http-contract). Its response updates the transcript, profile, and analysis together. The learner can ask to reevaluate or use **Retry assistant** with the same message after a failure. Opening the plan restores the saved results without starting new work.

See the [verification walkthrough](../../../docs/05-gap-analysis.md#verify-in-isolation), [D8](../../../.worklog/README.md#d8-drive-gap-analysis-from-learner-chat), and [D9](../../../.worklog/README.md#d9-verify-gap-evidence-and-bind-results-to-profile-versions).
