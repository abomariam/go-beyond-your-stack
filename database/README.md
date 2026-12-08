# Database

[`migrations/`](migrations/) defines the current PostgreSQL schema. Run the [local setup](../README.md#local-development). [`src/app.rs`](../src/app.rs) registers migrations, and [`build.rs`](../build.rs) watches their source directory.

| Tables | Stored values |
|---|---|
| `plans`, `plan_messages` | Plan ID, creation time, snapshot version, and ordered learner and assistant messages. |
| `plan_chat` | Current turn, attempt, status, and lease deadline. The current turn's committed tool result supports retry after a final-reply failure. |
| `plan_profiles`, `plan_profile_skills` | Current goal, experience, version, explicit unknown starting point, and ordered skill names, levels, and catalog IDs. |
| `plan_gap_analyses` | Validated requirements and evidence with the corresponding profile version. |
| `plan_learning_paths`, `plan_learning_tasks`, `plan_learning_prerequisites` | Current path revision and pace, progress version, ordered exercises with titles, descriptions, and completion status, and same-plan dependency edges. Retained tasks keep their IDs and completion status. |

The plan ID identifies each plan in the [public plan API](../src/README.md#http-contract). The migration removing token digests preserves existing plan IDs and related data. See [D21](../.worklog/README.md#d21-read-all-saved-plans-from-postgresql). The parent plan lock coordinates writes. A tool saves its profile, analysis, exercises, prerequisite edges, and result together. The task-position uniqueness constraint is deferred so a transaction can reorder retained tasks. Progress writes and successful chat state changes increment the snapshot version. See the [coaching implementation](../src/coaching/README.md), [path service](../src/learning_paths/README.md), and [D19](../.worklog/README.md#d19-let-the-coaching-agent-invoke-learning-path-tools).
