# Chat intake UI

**Start plan** creates a chat-enabled plan and opens its link. [`IntakeChat.tsx`](IntakeChat.tsx) automatically sends the opening turn when the bearer read reports it ready. The transcript shows the assistant’s question or the message that the profile draft is ready. Replies and retries use the current turn from [the bearer API](../../../src/README.md#http-contract). An in-flight turn from another visit is checked until it resolves or its claim expires. On a provider failure the saved transcript stays visible alongside **Retry assistant** and manual entry.

[`SavedPlan.tsx`](../pages/SavedPlan.tsx) passes the validated, saved assistant draft to the [profile panel](../profiles/README.md). A manual draft stays available if the assistant finishes while the learner is typing. After confirmation, the same composer sends learner messages through the [gap coach](../gaps/README.md). Pacing and exercise requests can produce a [revision preview](../learning-paths/README.md).

See the [intake walkthrough](../../../docs/04-chat-intake.md#verify-in-isolation), [D6](../../../.worklog/README.md#d6-confirm-chat-intake-before-handing-off-to-planning), and [D7](../../../.worklog/README.md#d7-save-intake-turns-before-calling-the-provider).
