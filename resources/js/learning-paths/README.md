# Saved learning path

[`SavedLearningPath.tsx`](SavedLearningPath.tsx) renders the exercise title, detailed description, estimate, and unmet prerequisites. [`PathProgress.tsx`](PathProgress.tsx) shows estimated minutes and exercise outcomes in the overview beside the skill profile. **Done** calls the [progress endpoint](../../../src/README.md#http-contract) and unlocks dependent exercises. The progress bar measures estimated minutes completed. A goal that is already covered shows an empty path.

The [chat flow](../chat/README.md) updates the path automatically. A saved update replaces the complete workspace snapshot. Retained exercises keep their IDs and completion status. See the [Rust path service](../../../src/learning_paths/README.md) and the [verification walkthrough](../../../docs/README.md#verify-the-workspace).
