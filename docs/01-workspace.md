# 01 · Explore the workspace

**Outcome.** A learner can try the interaction from chat through the next task in a working, clearly labeled sample workspace.

**Starting point.** Use the existing Inertia browser entry and a React sample with a confirmed profile, a gap summary, and three tasks. The sample runs with local component state. Profile persistence arrives in [03](03-skill-profile.md) and saved progress in [07](07-progress.md).

## Implementation tasks

Review and implement these in order. Each file describes one code change and how to exercise it.

| Task | Result to review |
|---|---|
| [1. Open the sample and try the scripted chat](01-workspace/01-entry-and-chat.md) | Open `/`, select a goal, and read the exchange. The connection check is available at `/setup`. |
| [2. Read the profile, gaps, and three exercises](01-workspace/02-profile-gaps-and-path.md) | Inspect the evidence for the path, the exercise finish conditions, and why A is next. |
| [3. Record progress, finish, and reset](01-workspace/03-progress-and-reset.md) | Exercise both task actions, watch the counts and prerequisites change, then reset to the revealed path. |

## Build

- Keep chat and the main task list visible together. On a narrow screen, keep the next task and chat controls reachable. Include the profile, “Why this path?”, estimates, prerequisites, and progress counts.
- Let the learner try a sample goal through chat and see the example response. Identify it as a scripted example. Use the same fields and status meanings the backend will later supply.
- Use three outcomes in order: write a Python response function (A), expose it as a FastAPI route (B, requires A), and validate a route parameter (C, requires B). Include a finish condition for each.
- Wire the task actions, prerequisite indicators, next-task highlight, and finished state. Keep the sample resettable for repeatable checks.

## Verify in isolation

Open the sample page without a provider key or saved plan. Run the frontend type check described in the [browser contract](../resources/README.md).

| Input or action | Expected output |
|---|---|
| Select the sample goal | The chat shows the example exchange. The main panel credits REST familiarity, shows Python and FastAPI gaps, and highlights A. |
| Mark A **Already know this** | The count reads 0 completed, 1 already known, 2 remaining. B becomes available. |
| Mark B and C **Done** | The count reads 2 completed, 1 already known, 0 remaining. The UI shows the path is finished. |
| Reset the sample and view it at phone width | A is next again. Chat, estimates, and both task actions remain reachable. |
