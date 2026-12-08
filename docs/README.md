# Learning path workspace

The [Rust](../src/README.md), [browser](../resources/README.md), [database](../database/README.md), and [test](../tests/README.md) contracts describe the automatic coaching flow. The [project README](../README.md) covers the hackathon brief and local setup.

## Learner experience

1. The learner starts a conversation by describing a role, a project, or a stack they want to learn. The plan link lets them resume the same conversation and path.
2. The coach asks focused questions about the goal and starting point when an answer would materially change the path. It records supported skills, levels, and experience. If the learner asks to proceed with unknowns, the coach uses the facts available and keeps unknowns explicit.
3. As soon as the coach has enough context, it automatically generates and saves the profile, gap analysis, and ordered exercises during that turn. The assistant explains the result and the workspace displays the saved profile and progress above the exercises.
4. When the learner corrects a profile fact, changes the goal, or asks to adapt the exercises or pace, the coach applies the change in the same turn. If the request is ambiguous, it asks for the missing fact. A question about the current plan gets a conversational answer.
5. The learner records completed exercises and can resume at the next available task. An automatic update carries forward outcomes on exercises whose learning objectives still apply. A covered goal has a saved path with zero exercises.

## Application design

- **One conversational orchestrator.** Run the opening message, follow-ups, corrections, and retries through one chat flow. The orchestrator chooses between a direct reply, a clarifying question, and a tool call. It calls the appropriate tool as soon as the evidence is sufficient. Rig runs the OpenAI Responses tool loop, as recorded in [D19](../.worklog/README.md#d19-let-the-coaching-agent-invoke-learning-path-tools).
- **Two tools backed by one service.** `generate_learning_path` takes the initial profile facts supported by the conversation. `update_learning_path` loads the saved profile and current path and takes only the changes supported by the learner's message. The server supplies plan identity and version context to both. A structured planner call drafts goal requirements and exercises inside either tool. The service reuses the domain checks for skill evidence, exercise coverage, dependencies, estimates, and progress.
- **One commit for each change.** Build and validate the proposed profile, analysis, and exercises before writing. Then commit the consistent snapshot in one PostgreSQL transaction. For pace or exercise-only changes, use the saved profile and current analysis. Check source versions under the plan lock so a concurrent edit or progress write cannot be overwritten. Return the committed revision, exercise changes, progress, and next task to the orchestrator for its reply.
- **One recovery flow.** Keep the learner message and attempt identity. If planning fails before commit, show a retryable chat error and keep the existing saved state usable. If the commit succeeds and the final assistant response fails, retry the reply using the committed tool result. Replaying the same turn must produce at most one path write.

## Verify the workspace

1. Start a plan with “I want to build my first FastAPI API. I’m a beginner in Python and have built REST APIs in Laravel for three years.” Verify that the profile, progress, and exercises appear in the same turn. On a second plan, start with “Learn FastAPI” and answer the clarifying question. The assistant saves the new path when it has enough context.
2. Record one available exercise as **Done**. Ask the assistant to limit future practice to 15 minutes per session. Verify that remaining exercises fit the limit and relevant completed work keeps its outcome. Ask a question about an exercise and verify that the saved exercises and progress stay the same.
3. Correct a profile fact in chat. Verify that the profile and exercises update together. Open the homepage in a private browser window and reopen the plan to check the current exercises and next task.
4. Follow the [provider failure walkthrough](../README.md#rehearse-provider-failure-locally). Retry the saved message and verify that the path remains usable and exercises appear only once.

Automated checks cover a synthetic Responses round trip, a failure after the tool commits, an upstream authentication failure, and progress eligibility. See the [test contract](../tests/README.md).
