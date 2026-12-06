# 2. Read the profile, gaps, and three exercises

**Review outcome.** Starting from the [scripted exchange](01-entry-and-chat.md), the learner can explain why the sample credits REST experience, why it includes Python and FastAPI, and what observable result each exercise requires. The initial path shows A as next with three remaining.

## Fixture and component contracts

| File | Planned edit |
|---|---|
| `resources/js/workspace/sample.ts` | Extend the chat fixture with typed, read-only `sampleProfile`, `sampleAnalysis`, and ordered `sampleTasks` values. Keep the example together so the transcript and path describe the same learner. |
| `resources/js/workspace/progress.ts` | Define the status vocabulary and a pure `summarizeProgress(tasks, statusById)` function for counts, unmet prerequisites by task ID, and the first eligible task ID. Task 3 supplies changing statuses to the same function. |
| `resources/js/workspace/ProfileSummary.tsx` | Render the confirmed sample goal, experience, skills with levels, and a **Why this path?** section with REST credit and the two gaps. |
| `resources/js/workspace/TaskPath.tsx` | Render the progress summary and ordered task list. Use task IDs as React keys. Show the estimate, addressed gap, finish condition, prerequisites, and a textual next/blocked indicator in each row. |
| `resources/js/pages/Workspace.tsx` | After goal selection, render `ProfileSummary` and `TaskPath` alongside the visible transcript. Supply the fixture and all-remaining progress to the child components. |
| `resources/js/workspace/README.md`, `resources/README.md` | Describe the fixture and status meanings, identify the owner of view state, and document the browser walkthrough. |

### Data the learner should see

- **Profile.** Use the goal from task 1, three years building REST APIs with Laravel, intermediate REST API, and intermediate Laravel. The scripted example establishes that the learner is new to Python. Keep the confirmed profile read-only in this sample.
- **Analysis.** Credit the learner's REST design experience because they already build resource endpoints. Explain the missing Python response-function and FastAPI route/validation outcomes. Use stable gap IDs such as `python-response` and `fastapi-routing` to connect each exercise to the relevant rationale. The starter graph supplies REST API (377), Laravel (4), Python (75), and FastAPI (430). Its parent IDs describe a skill taxonomy. Exercise prerequisites below express the teaching order.

| ID | Learner action and finish condition | Gap | Minutes | Requires |
|---|---|---|---:|---|
| A | Write a Python function that returns a book response. Calling it with `7` returns a dictionary containing `{"id": 7}`. | Python response function | 20 | None |
| B | Expose the function through `GET /books/{book_id}` in FastAPI. Requesting `/books/7` yields HTTP 200 and the JSON book response from A. | FastAPI routing | 30 | A |
| C | Validate the route parameter as an integer. `/books/abc` yields a validation response (HTTP 422) and `/books/7` still succeeds. | FastAPI routing | 15 | B |

These paths and responses are exercise instructions displayed to the learner. The application serves the sample over its Laravel route. It needs no FastAPI installation or executable Python example.

### Suggested TypeScript shape

```ts
type TaskId = 'A' | 'B' | 'C'
type TaskStatus = 'remaining' | 'completed' | 'already_known'
type StatusById = Readonly<Record<TaskId, TaskStatus>>

interface SampleTask {
    id: TaskId
    action: string
    finishCondition: string
    estimatedMinutes: number
    gapId: 'python-response' | 'fastapi-routing'
    prerequisiteIds: readonly TaskId[]
}
```

Give profile skills a catalog ID, display name, and confirmed level. Give each gap an ID, label, and learner-facing reason. In `summarizeProgress`, count tasks by recorded status, then scan the fixture in order for the first remaining task whose prerequisites are all completed or already known. Return `null` for the next ID when there is no eligible task. Availability and the next highlight are derived display values. Keep a single source of truth for each.

## Review the change

- Run `docker compose exec app npm run types:check`. Select the goal at `/` and compare all three rendered rows against the table. B should name A as its unmet prerequisite and C should name B. Expect **0 completed, 0 already known, 3 remaining** and a single **Next** label on A.
- Use Tailwind's responsive layout utilities to keep the transcript and task list side by side on a wide viewport. At phone width, use normal vertical scrolling and keep the chat control and next exercise easy to reach. Check at 375 CSS pixels and with keyboard navigation. Confirm that the full finish conditions, gap reasons, and estimates are readable without horizontal scrolling.
- Review this as a read-only path. Task 3 adds actions to the same rows. Component props and the static fixture supply all data for this task.
