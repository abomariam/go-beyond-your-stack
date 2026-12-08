# 09 · Recover from a failed call

**Outcome.** A learner can finish the planning journey after a provider failure and continue working on an existing path during an outage.

**Starting point.** Use a fresh plan for initial failures and a directly seeded in-progress plan for revision failures. Configure the provider test double to time out or return invalid data on one call, then succeed. Use the real provider separately for the successful agent demonstration.

**Implementation.** Recovery resumes from saved requests and analysis. An invalid key in local Compose exercises the normal OpenAI authentication failure. The workspace preserves current progress and offers retry with the saved message. See [D15](../.worklog/README.md#d15-recover-from-a-real-openai-authentication-failure).

## Build

- Present the failed operation and its recovery action in the workspace. Keep the typed request and last valid state visible. During intake, also offer manual profile entry.
- Retry the failed operation with its saved input. Prevent repeated sends, retries, and late responses from creating duplicate messages or overwriting newer plans. Validate every result before applying it.
- Keep saved plans readable and task actions functional when the provider is unavailable. Surface a concise error. Keep provider credentials and bearer links out of learner messages and logs. Default logs report a diagnostic reason. Raw response logging is an opt-in local debugging setting.

## Verify in isolation

Run `docker compose exec app cargo test --locked` for fixed provider failures and retry behavior.

| Input or action | Expected output |
|---|---|
| First generation times out after the learner confirms their profile | The saved profile, input, and any accepted gaps remain visible. The UI offers retry and shows that an initial path is still pending. |
| Retry twice while the provider recovers | One validated active path appears. Reload shows one copy of the learner's request and of each exercise. |
| Return a malformed response during a revision | The original tasks, estimates, and progress survive refresh. The learner can still mark the next task done. |
| Retry the revision after marking progress | The new preview uses the latest progress. Accepting it preserves the intervening completion. |
| Return HTTP 401 during assistant chat | Chat shows a retry action and keeps the saved message. A current path remains usable and the provider's response body stays out of the learner-facing error. |

## Evaluate the integrated product

Rehearse this screen recording in the documented Compose environment with synthetic data. Start with the working key and follow the [local credential failure walkthrough](../README.md#rehearse-provider-failure-locally) after the successful revision. Keep the full recording within three minutes.

| Time | Action | Evidence to capture |
|---|---|---|
| 0:00–0:35 | Describe the Laravel-to-FastAPI goal, answer a clarifying question, and confirm the profile. | Skills, levels, experience, and goal are visible. |
| 0:35–1:05 | Open the gap summary and generate the path. | A credited skill and a missing skill have reasons. An ordered exercise targets the gap and has an estimate. |
| 1:05–1:35 | Use both task actions on available tasks and revisit the plan link. | Counts distinguish completed and already known. The next task survives reopening. |
| 1:35–2:25 | Ask the live agent to split a remaining exercise, review, and accept. | The new exercises fit the requested time budget and preserve their parent's learning outcome. Previously satisfied outcomes keep their status. |
| 2:25–3:00 | Switch the local app to an invalid key and send a new chat message. | The workspace shows **Retry assistant** and preserves the message. Record progress on the current path during the failure. Mention that OpenAI rejected the credential while keeping the value off screen. |

Choose a demo path with enough remaining work for the split after both progress actions. Evaluate the live output for relevance, achievable finish conditions, sensible order, and fidelity to the learner's request. Use the deterministic failure cases above for repeatable regression checks.
