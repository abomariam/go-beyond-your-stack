# 3. Record progress, finish, and reset

**Review outcome.** From the [three-task sample](02-profile-gaps-and-path.md), a learner can use either action on an eligible task, see which task unlocks, finish the path, and reset for another walkthrough. All interactions run in the mounted React page.

## Files and state transitions

| File | Planned edit |
|---|---|
| `resources/js/workspace/progress.ts` | Add the pure transition `recordOutcome(tasks, statusById, taskId, outcome)`. Limit `outcome` to `'completed' \| 'already_known'`. Reuse the unmet-prerequisite calculation from task 2. |
| `resources/js/pages/Workspace.tsx` | Own `statusById` in React `useState`, initialized with A, B, and C remaining. Pass the derived summary and an `onRecordOutcome` callback to `TaskPath`. Handle **Reset sample** at page level. |
| `resources/js/workspace/TaskPath.tsx` | Add native **Done** and **Already know this** buttons to eligible rows. Show unmet prerequisites on blocked rows and the recorded status on addressed rows. Present a finished message alongside the final counts. |
| `resources/js/workspace/README.md`, `resources/README.md` | Document the action semantics, reset versus fresh load, and the desktop and phone checks below. |

1. **Record.** Use a functional state update, `setStatusById(previous => recordOutcome(sampleTasks, previous, taskId, outcome))`, so the transition checks the latest state. Accept an action only when the target is remaining and all its prerequisites are satisfied. Return the previous map for a blocked or previously addressed task. Otherwise copy the map and replace exactly one status. Either action satisfies dependents. Only **Done** increments the completed count.
2. **Render.** Run `summarizeProgress` against the updated map on each render. Highlight the first eligible task. Keep blocked tasks visible and name their unmet prerequisites. When `remaining === 0`, show **Path finished**, the three final counts, and no next-task highlight. Use text labels and a polite status announcement so changes are perceivable with a keyboard or screen reader.
3. **Reset.** Offer **Reset sample** after the goal has been selected, including on the finished screen. Restore all three entries to remaining and keep `revealed` true. The same transcript, confirmed profile, and path stay visible with A next. A fresh page load starts with the goal button as specified in task 1.
4. **Storage and API contract.** The status map lives in component memory. Each button calls the page callback directly. The sample adds zero API endpoints, database tables, SQL statements, browser-storage keys, or dependencies.

## Walk the state transitions

Start at `/`, activate the sample goal, and keep the progress summary in view.

| Action | Completed | Already known | Remaining | Observable result |
|---|---:|---:|---:|---|
| Select goal | 0 | 0 | 3 | A offers both actions. B requires A and C requires B. |
| Inspect C while B is outstanding | 0 | 0 | 3 | C explains what blocks it and offers no active action. |
| A → **Already know this** | 0 | 1 | 2 | B becomes next. A displays the learner's claim. C still requires B. |
| B → **Done** | 1 | 1 | 1 | C becomes next. B displays completed. |
| C → **Done** | 2 | 1 | 0 | The path is finished. The final breakdown and reset control are visible. |
| **Reset sample** | 0 | 0 | 3 | The exchange stays visible once. A is next again, B and C are blocked. |
| A → **Done** after reset | 1 | 0 | 2 | B also unlocks through completion. Rapid repeated activation on A cannot count it twice. |

Repeat the finish and reset sequence at phone width. Reach the chat, estimates, and both eligible-task actions by keyboard and touch. On desktop, check that acting on a task keeps the conversation in view. Inspect browser network traffic during a progress update and reset to confirm both happen locally.

For final review, run `docker compose exec app npm run types:check` and `docker compose exec app cargo test --locked` using the [repository setup](../../README.md#local-development). The Rust suite covers HTTP routes. The state-transition table is the manual browser check for the React behavior. Compare the observed results against the [milestone acceptance table](../01-workspace.md#verify-in-isolation).
