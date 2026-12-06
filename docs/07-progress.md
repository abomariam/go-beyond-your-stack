# 07 · Record and resume progress

**Outcome.** The learner can act on a task, see what that unlocks, and resume at the correct place through the plan link.

**Starting point.** Seed the three-task chain A → B → C from [06](06-learning-path.md) with every task remaining. Seed a second plan to check isolation. Exercise the normal browser and HTTP actions without a provider.

## Planning rationale

The initial design treated Skip as deferring an exercise. The participant clarified that it means “I already know this.” Counting that outcome separately lets learners unlock dependent work while keeping an accurate record of which exercises they practiced. The same distinction applies when a revision retains the outcome.

## Build

- Store one current status per task. Use **Done** for a completed exercise and **Already know this** for the learner's claim to that specific outcome. Remaining includes available and blocked tasks.
- Treat either recorded outcome as satisfying a prerequisite. Highlight the earliest remaining task in plan order whose prerequisites are satisfied. Show a blocked task's unmet prerequisite and defer its actions until it is available.
- Accept updates only for eligible tasks in the addressed plan. Repeating the same request must have the same effect as sending it once. Derive counts and the next task from saved state.
- When every task has been addressed, show the final breakdown and that there is no next task. Preserve the distinction between practiced and already-known material on later visits.

## Verify in isolation

| Input or action | Expected output |
|---|---|
| Mark A **Already know this** twice | 0 completed, 1 already known, 2 remaining. B unlocks. The learner receives credit for A's outcome alone. |
| Attempt to complete C while B is outstanding | The server preserves the current state. The UI identifies B as C's prerequisite. |
| Mark B **Done**, then open the link in another browser | The page shows 1 completed, 1 already known, 1 remaining, with C next. |
| Mark C **Done** and open a separate plan | The first plan finishes with 2 completed and 1 already known. The second plan retains its original progress. |
| Submit a task ID from the second plan through the first plan's action | The request is rejected and both plans keep their saved state. |
