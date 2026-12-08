# 07 · Record and resume progress

**Outcome.** The learner can act on a task, see what that unlocks, and resume at the correct place through the plan link.

**Starting point.** Seed the three-task chain A → B → C from [06](06-learning-path.md) with every task remaining. Seed a second plan to check isolation. Exercise the normal browser and HTTP actions without a provider.

## Planning rationale

The initial design treated Skip as deferring an exercise. The participant clarified that it means “I already know this.” Counting that outcome separately lets learners unlock dependent work while keeping an accurate record of which exercises they practiced. The same distinction applies when a revision retains the outcome.

The participant chose final outcomes and read-only outdated paths. Completed exercises remain recorded for the replacement path in [08](08-plan-revisions.md). See [D13](../.worklog/README.md#d13-record-final-outcomes-only-on-the-current-path).

## Build

- Store one current status per task. Use **Done** for a completed exercise and **Already know this** for the learner's claim to that specific outcome. Remaining includes available and blocked tasks.
- Treat either recorded outcome as satisfying a prerequisite. Highlight the earliest remaining task in plan order whose prerequisites are satisfied. Show a blocked task's unmet prerequisite and defer its actions until it is available.
- Accept updates only for eligible tasks on the addressed plan’s current path. Repeating the same outcome leaves the saved status in place. An opposite outcome is rejected after the first one is recorded. Derive counts and the next task from saved state.
- Fill the progress bar with the estimated minutes of completed and already-known exercises, with separate exercise counts below it. When every task has been addressed, show a full bar and the final breakdown. Preserve the distinction between practiced and already-known material on later visits.

## Verify in isolation

Run `docker compose exec app cargo test --locked --test path_progress` for seeded paths, or use the browser’s exercise buttons on a saved plan.

| Input or action | Expected output |
|---|---|
| Mark A **Already know this** twice | 0 completed, 1 already known, 2 remaining. B unlocks. The learner receives credit for A's outcome alone. |
| Attempt to complete C while B is outstanding | The server preserves the current state. The UI identifies B as C's prerequisite. |
| Mark B **Done**, then open the link in another browser | The page shows 1 completed, 1 already known, 1 remaining, with C next. |
| Mark C **Done** and open a separate plan | The first plan finishes with 2 completed and 1 already known. The second plan retains its original progress. |
| Submit a task ID from the second plan through the first plan's action | The request is rejected and both plans keep their saved state. |
| Edit the profile or refresh the analysis after recording progress | The older path retains its counts and recorded outcomes. Its actions are unavailable, and a stale tab receives a conflict if it tries to record another outcome. |
