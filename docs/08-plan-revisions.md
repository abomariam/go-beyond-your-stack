# 08 · Revise a path in progress

**Outcome.** The learner can ask for a different pace, correct a skill assumption, or change the goal in the same conversation. They can see exactly how accepting the change will affect their progress.

**Starting point.** Seed a saved plan with a profile, gap analysis, and task statuses equivalent to [07](07-progress.md). Provide a fixed revision proposal to verify the state changes. Repeat the pacing example with the live provider to evaluate its usefulness.

The participant chose to save updated analysis immediately and show completed exercises outside the revised goal in a separate carry-forward section. Exercise changes require acceptance. Earlier paths remain available in read-only history. See [D13](../.worklog/README.md#d13-record-final-outcomes-only-on-the-current-path) and [D14](../.worklog/README.md#d14-preview-exercise-revisions-after-saving-updated-analysis).

## Build

- Send the request, goal, confirmed skills, active outcomes, and progress to the model. Ask for a proposed change with explicit references to any retained tasks. Reassess gaps when the learner changes the goal or corrects the profile.
- Save confirmed chat corrections and updated analysis before generating the preview. Show the old and proposed goal or pacing, the exercises retained, added, or removed, estimates, and resulting counts. Apply exercise changes after acceptance. Declining keeps the saved exercises and their outcomes available.
- Reuse a task ID and its progress for a retained outcome with the same finish condition. Give changed or split outcomes new IDs and remaining status. Keep removed work in read-only history. Show completed removed exercises separately from active progress.
- Apply an accepted revision and recompute availability as one database update transaction. Check that the proposal still matches the plan state on which it was based. If progress changed in another tab, ask the learner to refresh the preview.

## Verify in isolation

Run `docker compose exec app cargo test --locked --test path_progress` for fixed revisions. To verify live, ask in chat for 15-minute sessions and split a remaining exercise. Review the finish conditions and dependencies, accept, then reopen the link.

| Input or action | Expected output |
|---|---|
| With A done, ask “I have 15 minutes per session. Can you split B?” | A live proposal splits the 30-minute B into achievable exercises of at most 15 minutes each. The preview shows how the two finish conditions together cover B and which task C will depend on. |
| Accept the split of B into B1 and B2 | A stays done. B1, B2, and C are remaining. B1 is next, C waits for the required replacement work, and reload restores this revision. |
| Decline that same proposal on a fresh fixture | The conversation records the decision. The original three tasks, estimates, and counts remain active. |
| Change a Python API goal to a Python CLI goal | The profile and analysis show the CLI goal before path acceptance. After accepting, a retained Python outcome keeps its already-known status, an obsolete completed exercise appears under **Completed work carried forward**, and a new CLI outcome starts remaining. |
| Mark B done in a second tab before accepting an older preview | Acceptance detects the stale preview and preserves the newly recorded completion. |
