# 06 · Generate the learning path

**Outcome.** The learner can generate, read, and reopen a plan of concrete exercises that close their identified gaps.

**Starting point.** Supply a saved profile and analysis from [05](05-gap-analysis.md), or seed both directly. A fixed exercise proposal lets this slice run independently of chat and live model availability.

## Build

- Ask the LLM to draft exercises against the saved gaps. Each exercise needs a learner action, observable finish condition, positive estimated practice time in minutes, addressed gap, and prerequisites drawn from the proposed tasks.
- Validate coverage of the gaps, prerequisite references, and absence of cycles. Order prerequisites before their dependents and assign stable server-side task IDs. Multiple independent tasks can be available at the same time.
- Save the whole validated path together. Render the tasks from saved backend state, showing the first eligible task as next. Opening a plan or refreshing the page reads the saved path.
- Handle a fully covered goal immediately with an empty path and explanation. For a failed first generation, retain the profile and gaps and allow retry.

## Verify in isolation

| Input or action | Expected output |
|---|---|
| Return the sample tasks in reverse order: C validates a parameter (15 min), B exposes a route (30 min), A writes a response function (20 min), with C depending on B and B on A | The page orders A, B, C and highlights A. Each row shows its finish condition, gap, and estimate. Reload preserves IDs and order. |
| Propose two tasks that depend on each other, an unknown prerequisite, or a zero-minute task | Each invalid proposal is rejected as a whole. The profile and analysis remain available for retry. |
| Supply a covered goal with zero gaps | The learner sees the reason there are no exercises. No generation call is needed. |
| Generate for the Gleam CLI analysis | Exercises build toward an observable CLI result, such as reading a fixture file and printing its line count. An unrelated API exercise would fail the evaluation. |
