# 04 · Describe a goal in chat

**Outcome.** A learner can have a real conversation about a goal and turn it into a profile they recognize and can edit.

**Starting point.** Use one empty plan and the draft/confirm fields from [03](03-skill-profile.md). For an isolated integration test, seed the plan and substitute a known provider reply. Also verify at least one successful live exchange.

**Implementation.** **Start plan** saves a link and automatically starts chat on the saved page. An explicit “continue with what you have” allows a draft with labeled suggestions and unknowns. Confirmation uses the same profile form as manual entry. See the [Rust intake contract](../src/intake/README.md), [browser intake contract](../resources/js/intake/README.md), [intake and planning decision](../.worklog/README.md#d6-confirm-chat-intake-before-handing-off-to-planning), and [storage and recovery decision](../.worklog/README.md#d7-save-intake-turns-before-calling-the-provider).

## Build

- Send the message and relevant plan context through a server-side provider adapter. Configure the provider and model on the server. Keep credentials out of browser props, logs, and stored conversations.
- Request either one focused clarifying question or a structured profile draft. Validate the reply in Rust. Preserve the distinction between a learner's stated skill level and a suggestion needing confirmation.
- Persist the learner's message once. Render the question or editable draft, then reuse the manual confirmation flow. A timeout or malformed reply exposes retry and manual profile entry.

## Verify in isolation

Run `docker compose exec app cargo test --locked --test chat_intake` for fixed Responses API replies. Configure the key as described in the [local run instructions](../README.md#local-development) before the live check. Start with a broad goal and answer the resulting question with the specific FastAPI example.

| Input or action | Expected output |
|---|---|
| “I want to get better at backend development.” | Chat asks a question whose answer would narrow the goal, such as what the learner wants to build. The app waits for clarification. |
| “I want a FastAPI book API. I've built Laravel REST APIs for three years, intermediate in both. I'm new to Python.” | A live response proposes the FastAPI goal and preserves the stated skills, levels, and experience. The learner can correct the draft before saving. |
| “I want to build a Gleam CLI” | The draft or follow-up retains the learner's goal and can request missing experience. |
| Return malformed structured output, then retry with a valid draft | The saved message remains visible, the invalid draft is discarded, and retry yields one usable draft. |
| Ask “Continue without my experience” after a clarification, then open the link in a private window | The draft reopens with unshared experience blank and any suggested levels labeled. The learner can correct and confirm it. |

Evaluate meaning rather than exact wording. A successful HTTP response alone does not show that the agent understood the learner.
