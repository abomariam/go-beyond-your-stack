# 04 · Describe a goal in chat

**Outcome.** A learner can have a real conversation about a goal and turn it into a profile they recognize and can edit.

**Starting point.** Use one empty plan and the draft/confirm fields from [03](03-skill-profile.md). For an isolated integration test, seed the plan and substitute a known provider reply. Also verify at least one successful live exchange.

## Build

- Send the message and relevant plan context through a server-side provider adapter. Configure the provider and model on the server. Keep credentials out of browser props, logs, and stored conversations.
- Request either one focused clarifying question or a structured profile draft. Validate the reply in Rust. Preserve the distinction between a learner's stated skill level and a suggestion needing confirmation.
- Persist the learner's message once. Render the question or editable draft, then reuse the manual confirmation flow. A timeout or malformed reply exposes retry and manual profile entry.

## Verify in isolation

| Input or action | Expected output |
|---|---|
| “I want to get better at backend development.” | Chat asks a question whose answer would narrow the goal, such as what the learner wants to build. The app waits for clarification. |
| “I want a FastAPI book API. I've built Laravel REST APIs for three years, intermediate in both. I'm new to Python.” | A live response proposes the FastAPI goal and preserves the stated skills, levels, and experience. The learner can correct the draft before saving. |
| “I want to build a Gleam CLI” | The draft or follow-up retains the learner's goal and can request missing experience. |
| Return malformed structured output, then retry with a valid draft | The saved message remains visible, the invalid draft is discarded, and retry yields one usable draft. |

Evaluate meaning rather than exact wording. A successful HTTP response alone does not show that the agent understood the learner.
