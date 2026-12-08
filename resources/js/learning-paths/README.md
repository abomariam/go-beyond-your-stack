# Saved learning path UI

[`SavedLearningPath.tsx`](SavedLearningPath.tsx) reads the [bearer snapshot](../../../src/README.md#http-contract) from the saved-plan page. It displays the saved goal, each exercise's finish condition, practice estimate, addressed skill, and the exercise titles it requires. The server's next ID highlights the first available task. Independent later exercises remain available. The two outcome buttons send the exercise ID and outcome to the server, which owns eligibility and progress. The browser uses the returned snapshot for counts, prerequisite states, and the next task.

Opening the plan restores recorded outcomes and pending prerequisites. The [conversation](../intake/IntakeChat.tsx) checks pending generation via reads. The **Retry path generation** action submits a new attempt against the current analysis after a failure. A covered goal explains the empty path. A newer analysis or profile makes an outdated path read-only and preserves its counts and exercise statuses.

See the [learning path walkthrough](../../../docs/06-learning-path.md#verify-in-isolation), [progress walkthrough](../../../docs/07-progress.md#verify-in-isolation), [D11](../../../.worklog/README.md#d11-generate-the-first-path-automatically-and-retain-saved-exercises), and [D13](../../../.worklog/README.md#d13-record-final-outcomes-only-on-the-current-path).
