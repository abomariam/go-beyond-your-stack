# Saved learning path UI

[`SavedLearningPath.tsx`](SavedLearningPath.tsx) reads the [bearer snapshot](../../../src/README.md#http-contract) from the saved-plan page. It displays the saved goal, each exercise's finish condition, practice estimate, addressed skill, and the exercise titles it requires. The server's next ID highlights the first available task. Independent later exercises remain available. Saved exercises are read-only until the progress milestone.

Opening the plan displays any saved result. The [conversation](../intake/IntakeChat.tsx) checks pending generation via reads. The **Retry path generation** action submits a new attempt against the current analysis after a failure. A covered goal explains the empty path, and a newer analysis or profile displays a notice above the existing exercises.

See the [learning path walkthrough](../../../docs/06-learning-path.md#verify-in-isolation) and [D11](../../../.worklog/README.md#d11-generate-the-first-path-automatically-and-retain-saved-exercises).
