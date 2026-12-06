# Sample workspace

[`Workspace.tsx`](../pages/Workspace.tsx) owns the `revealed` flag and exercise statuses for a single page visit. Selecting the FastAPI goal reveals the transcript, the confirmed sample profile, the gap rationale, and the interactive exercise list. A full reload starts at goal selection.

[`SampleChat.tsx`](SampleChat.tsx) renders either the goal button or the two labeled messages according to its `revealed` prop. The button calls `onSelectGoal`. [`sample.ts`](sample.ts) holds the synthetic goal and both messages. The scripted exchange runs entirely in React. The route and interaction choice is recorded in [D2](../../../.worklog/README.md#d2-open-the-scripted-sample-at-the-home-route).

[`sample.ts`](sample.ts) also defines the profile, analysis, and ordered exercises. Profile skills and gaps reference IDs in the [starter skill catalog](../../../skills.json). Each exercise references a gap by its fixture key and prerequisites by exercise ID. [`ProfileSummary.tsx`](ProfileSummary.tsx) explains which experience transfers and why the two gaps matter.

[`progress.ts`](progress.ts) computes counts, unmet prerequisites, and the first eligible exercise from the ordered tasks and their status map. Both `completed` and `already_known` satisfy prerequisites. All three exercises start `remaining`, including blocked exercises. [`TaskPath.tsx`](TaskPath.tsx) displays this summary alongside finish conditions, estimates, and gap labels. The status meanings are recorded in [D3](../../../.worklog/README.md#d3-count-practiced-and-already-known-exercises-separately).

**Done** records `completed`. **Already know this** records `already_known`. Both actions call `recordOutcome` through a functional React state update. The transition checks current prerequisites and only changes an eligible, remaining exercise. Repeated actions preserve the first outcome. When the remaining count reaches zero, the progress summary announces **Path finished**. **Reset sample** restores the initial statuses and returns focus to the learning path heading while keeping the conversation and profile open.

The [browser contract](../../README.md#working-rules) describes how to review the desktop and phone interactions.
