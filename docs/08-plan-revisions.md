# 08 · Revise a path in progress

**Outcome.** The learner can ask for a different pace, correct a skill assumption, or change the goal in the same conversation. They can see exactly how accepting the change will affect their progress.

**Starting point.** Seed a saved plan with a profile, gap analysis, and task statuses equivalent to [07](07-progress.md). Provide a fixed revision proposal to verify the state changes. Repeat the pacing example with the live provider to evaluate its usefulness.

The participant asked that completed work on an outdated path carry forward when a replacement path is accepted. Confirm how to display completed exercises whose outcome falls outside the revised goal during revision planning. Outdated paths already preserve their outcomes in read-only mode. See [D13](../.worklog/README.md#d13-record-final-outcomes-only-on-the-current-path).

## Build

- Send the request, goal, confirmed skills, active outcomes, and progress to the model. Ask for a proposed change with explicit references to any retained tasks. Reassess gaps when the learner changes the goal or corrects the profile.
- Show the old and proposed goal or pacing, tasks retained, added or removed, estimates, and resulting counts. Let the learner accept or decline before changing the active profile, goal, analysis, or path.
- Reuse a task ID and its progress only for a retained outcome with the same finish condition, including when it moves in the order. Give materially changed or split outcomes new IDs and remaining status. Keep removed work in plan history and exclude it from active counts.
- Apply an accepted revision and recompute availability as one database update transaction. Check that the proposal still matches the plan state on which it was based. If progress changed in another tab, ask the learner to refresh the preview.

## Verify in isolation

| Input or action | Expected output |
|---|---|
| With A done, ask “I have 15 minutes per session. Can you split B?” | A live proposal splits the 30-minute B into achievable exercises of at most 15 minutes each. The preview shows how the two finish conditions together cover B and which task C will depend on. |
| Accept the split of B into B1 and B2 | A stays done. B1, B2, and C are remaining. B1 is next, C waits for the required replacement work, and reload restores this revision. |
| Decline that same proposal on a fresh fixture | The conversation records the decision. The original three tasks, estimates, and counts remain active. |
| Change a Python API goal to a Python CLI goal | A retained Python outcome marked already known keeps that status. An obsolete routing outcome leaves the active count. A new CLI outcome starts remaining. |
| Mark B done in a second tab before accepting an older preview | Acceptance detects the stale preview and preserves the newly recorded completion. |
