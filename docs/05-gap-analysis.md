# 05 · Understand the gaps

**Outcome.** Given a confirmed profile and a goal, the learner sees which requirements they already meet, where experience transfers, and what they need to learn.

**Starting point.** Load a confirmed profile from [03](03-skill-profile.md) directly into a test plan. Chat intake is optional. A fixed model response can supply a candidate set of goal requirements for repeatable tests.

## Planning rationale

The first proposal used two curated API goals. The participant clarified that these were examples and that any starting stack, skill set, or goal should be supported. The planned approach lets the model propose requirements beyond the starter catalog and gives Rust responsibility for validating the result before it becomes part of the plan.

## Build

- Ask the LLM to derive skill requirements and target levels from the specific goal. Provide relevant entries from the starter graph. Support additional skills such as Gleam using plan-local identifiers.
- For each requirement, show the target, available evidence from the confirmed profile, and a short rationale. Credit partial transfer and identify the remaining outcome. If experience is unclear and would change the result, ask for clarification.
- Validate references and reconcile duplicates before saving the analysis. Use the graph's parent relationships to find related skills. A parent relationship alone supplies insufficient evidence of proficiency in its children.
- Render the analysis even when it yields zero gaps. Let the learner correct the underlying profile and explicitly refresh the analysis. Keep the previous saved result available if the refresh fails.

## Verify in isolation

| Input or action | Expected output |
|---|---|
| Intermediate REST API and Laravel, new to Python, goal of a FastAPI book API | Basic REST design is credited with a reason. Python needed for the project and FastAPI routing appear as gaps. |
| Same goal, same REST experience, sufficient Python proficiency | Introductory Python drops out of the gaps. FastAPI-specific work remains. |
| SQL experience, goal of a Gleam file-processing CLI | The analysis includes relevant Gleam and file-processing outcomes. SQL experience alone earns no credit for Gleam. |
| Confirmed profile meets every requirement in a fixed response | The page explains that all requirements are covered and shows zero gaps. |

Use fixed responses to test matching and persistence. With a live provider, check that each claimed transfer cites actual profile evidence and each gap serves the stated goal.
