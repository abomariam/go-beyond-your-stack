# 05 · Understand the gaps

**Outcome.** Given a confirmed profile and a goal, the learner sees which requirements they already meet, where experience transfers, and what they need to learn.

**Starting point.** Load a confirmed profile from [03](03-skill-profile.md) directly into a test plan. Chat intake is optional. A fixed model response can supply a candidate set of goal requirements for repeatable tests.

**Implementation.** Start with the learner’s next chat message. The coach runs analysis when it has enough information or the learner asks to proceed. The same conversation handles questions, profile corrections, and requests to evaluate again. Opening or refreshing the link restores the saved panel. See [D8](../.worklog/README.md#d8-drive-gap-analysis-from-learner-chat) and [D9](../.worklog/README.md#d9-verify-gap-evidence-and-bind-results-to-profile-versions).

## Planning rationale

The first proposal used two curated API goals. The participant clarified that these were examples and that any starting stack, skill set, or goal should be supported. The planned approach lets the model propose requirements beyond the starter catalog and gives Rust responsibility for validating the result before it becomes part of the plan.

## Build

- Ask the LLM to derive skill requirements and target levels from the specific goal. Provide relevant entries from the starter graph. Support additional skills such as Gleam using plan-local identifiers.
- For each requirement, show the target, available evidence from the confirmed profile, and a short rationale. Credit partial transfer and identify the remaining outcome. If experience is unclear and would change the result, ask for clarification.
- Validate references and reconcile duplicates before saving the analysis. Use the graph's parent relationships to find related skills. A parent relationship alone supplies insufficient evidence of proficiency in its children.
- Render the analysis even when it yields zero gaps. Let the learner correct the profile and request a refresh in chat. Keep the previous result available if the refresh fails. If its profile version is older, display a notice above it.

## Verify in isolation

Run `docker compose exec app cargo test --locked --test gap_chat`. To try live, open a confirmed plan and send a chat message asking what you still need to learn. Reopen its link to verify that the transcript and analysis restore without a model request.

| Input or action | Expected output |
|---|---|
| Intermediate REST API and Laravel, new to Python, goal of a FastAPI book API | Basic REST design is credited with a reason. Python needed for the project and FastAPI routing appear as gaps. |
| Same goal, same REST experience, sufficient Python proficiency | Introductory Python drops out of the gaps. FastAPI-specific work remains. |
| SQL experience, goal of a Gleam file-processing CLI | The analysis includes relevant Gleam and file-processing outcomes. SQL experience alone earns no credit for Gleam. |
| Confirmed profile meets every requirement in a fixed response | The page explains that all requirements are covered and shows zero gaps. |
| Ask why REST transfers, then say “My Python level is advanced. Please rerun.” | The coach explains the transfer and then publishes the profile correction and refreshed analysis together. FastAPI remains a gap. |
| Make a refresh return an invalid evidence reference | The earlier panel remains available and **Retry assistant** uses the saved message. |

Use fixed responses to test matching and persistence. With a live provider, check that each claimed transfer cites actual profile evidence and each gap serves the stated goal.
