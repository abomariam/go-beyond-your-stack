# Saved learning path UI

[`SavedLearningPath.tsx`](SavedLearningPath.tsx) reads the [bearer snapshot](../../../src/README.md#http-contract) from the saved-plan page. The overview puts the saved goal and progress above the ordered exercise cards. Its single progress bar shows the share of estimated minutes covered by completed and already-known exercises. The exercise count and separate outcome totals follow [D13](../../../.worklog/README.md#d13-record-final-outcomes-only-on-the-current-path). Each card groups its status, practice estimate, and skill near the exercise title, followed by its finish condition and prerequisites.

The server's next ID highlights the first available task and powers **Jump to next exercise** on the active path. Independent later exercises remain available. The two outcome buttons send the exercise ID and outcome to the server, which owns eligibility and progress. The browser uses the returned snapshot for counts, prerequisite states, and the next task. See [D18](../../../.worklog/README.md#d18-keep-coaching-beside-the-active-learning-path) for the saved plan layout.

Opening the plan restores recorded outcomes and pending prerequisites. The [conversation](../intake/IntakeChat.tsx) checks pending generation via reads. The **Retry path generation** action submits a new attempt against the current analysis after a failure. A covered goal explains the empty path. A newer analysis or profile makes an outdated path read-only and preserves its counts and exercise statuses.

[`RevisionPanel.tsx`](RevisionPanel.tsx) shows saved and proposed goals, pacing, exercises, and counts. The learner can accept or decline, and a stale preview offers a refresh against current progress. [`PathHistory.tsx`](PathHistory.tsx) displays earlier paths and retired completed work separately from active progress.

The revision panel shows the saved request on failure and offers **Retry revision**. While retrying, it shows generation status and leaves the current path available for progress.

See the [learning path walkthrough](../../../docs/06-learning-path.md#verify-in-isolation), [progress walkthrough](../../../docs/07-progress.md#verify-in-isolation), [revision walkthrough](../../../docs/08-plan-revisions.md#verify-in-isolation), and [D14](../../../.worklog/README.md#d14-preview-exercise-revisions-after-saving-updated-analysis).
