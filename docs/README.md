# Learning path workspace

## Product specification

A developer describes their current skills and a goal in chat, checks what the app understood, and gets an ordered set of exercises they can work through. The goal can be a role, project, or new stack. The learner can return through the plan's link, record progress, or ask for a different path as their needs change.

The workspace at `/` shows a scripted conversation, confirmed sample profile, gap analysis, and three exercises with local progress and reset. **New plan** starts live chat intake with an editable profile draft and a manual entry option. After confirmation, chat can explain and update gap analysis. The first saved analysis generates an ordered exercise path with persistent progress. The conversation, profile, analysis, exercises, and outcomes reopen through the plan link. The [project README](../README.md) covers the hackathon brief and local setup.

### The learner's experience

1. **Start a conversation.** “I've built REST APIs with Laravel for three years. I want to build my first API with FastAPI.” The learner gets a unique revisit link for this conversation and plan. They can start a separate conversation for another goal. Anyone with a plan's link can open and update it without an account.
2. **Confirm a profile.** Chat asks for information that would affect the plan, such as the learner's Python experience. The learner reviews and edits the proposed skills, proficiency levels, experience, and goal. Unknown experience stays unknown until clarified.
3. **Understand the gaps.** A “Why this path?” panel identifies the goal's requirements, what transfers from the confirmed profile, and what the learner needs to practice. In the example, experience designing REST endpoints can transfer while using FastAPI routing remains a gap. A learner can correct an assumption.
4. **Work the path.** The main panel highlights the next available exercise. Each task names an observable outcome, a finish condition, an estimated practice time in minutes, the gap it addresses, and any prerequisites. If the learner already meets every requirement, the app explains why the path has zero tasks.
5. **Record progress.** **Done** records a finished exercise. **Already know this** is the Skip action and records self-reported knowledge of that particular outcome. Either satisfies the task for dependent exercises. The summary counts completed, already known, and remaining tasks separately.
6. **Adapt or start fresh.** “I have 15 minutes per session” or “I want to build a CLI instead” opens a proposed revision. The learner can inspect and accept or decline it. Accepted revisions retain progress on surviving outcomes and show what was removed. Starting a new plan creates an independent history. Copying a profile between plans remains an open enhancement.

### Components and interactions

| Component | Responsibility and handoff |
|---|---|
| React and Inertia | Render chat, editable profile, gap summary, tasks, revision preview, and progress. The saved-plan page receives the public skill catalog through Inertia and loads the conversation and profile through the bearer API. Send learner actions to same-origin routes and display the saved result or a recoverable error. |
| Laravel Rust | Resolve the plan link, load its state, coordinate model calls, validate proposed changes, compute task eligibility, and save accepted updates. The server owns task identity and progress. |
| Skill catalog | Supply stable names and IDs from the [starter graph](../skills.json). Parent links describe a taxonomy. The planner determines teaching prerequisites from the goal and outcomes. New skills can be represented in the plan. |
| LLM provider | OpenAI GPT-6.2 Sol asks focused questions, proposes an editable profile, evaluates the confirmed profile against the goal, and drafts exercises for the saved gaps. A later step adds revision proposals. Fixed responses make individual capabilities testable. |
| PostgreSQL | Store each conversation, confirmed profile, goal, accepted analysis, active tasks, progress, and information needed to apply or decline a proposed revision. Opening the same link restores this state. |

During generation, Laravel sends the minimum relevant learning context to the model, validates its response, saves a complete result, and returns it to the browser. During progress updates it reads and writes PostgreSQL directly. If generation fails, the learner can retry from saved input. If revision fails, the current path stays usable. Implementation follows the [Rust](../src/README.md), [browser](../resources/README.md), [database](../database/README.md), and [test](../tests/README.md) contracts. The [decision log](../.worklog/README.md) records accepted implementation decisions. The remaining milestones describe their planned behavior.

### Delivery milestones

Each row ends with a browser-visible result. The order supports incremental delivery. Each file also describes how to supply its starting state directly so verification can focus on that milestone without replaying earlier conversations or relying on future features.

| Step | Usable result | Hackathon capability |
|---|---|---|
| [01 · Explore the workspace](01-workspace.md) | Walk a sample path and try both task actions in the browser. | Learning path and progress UX |
| [02 · Start and revisit plans](02-plan-links.md) | Save a conversation and resume it by link in another browser. | Persistence and multiple goals |
| [03 · Confirm the skill profile](03-skill-profile.md) | Enter, correct, save, and reopen a profile for a free-form goal. | Skill profile |
| [04 · Describe a goal in chat](04-chat-intake.md) | Use a real model to turn a conversation into a reviewable profile. | Agent and skill profile |
| [05 · Understand the gaps](05-gap-analysis.md) | See what transfers and which skills the goal still requires. | Gap analysis |
| [06 · Generate the learning path](06-learning-path.md) | Open an ordered, estimated set of exercises tied to those gaps. | Learning path and agent |
| [07 · Record and resume progress](07-progress.md) | Mark outcomes, unlock work, and resume at the next task. | Progress check |
| [08 · Revise a path in progress](08-plan-revisions.md) | Preview and accept a changed path while preserving earned progress. | Progress check and agent |
| [09 · Recover from a failed call](09-recovery.md) | Recover from interrupted planning and finish the demo journey. | Agent failure handling and evaluation |

The milestones share the synthetic Laravel-to-FastAPI example so the final demo can follow one learner. Use the Gleam CLI example in steps 03–06 to check that an unrelated stack and goal outside the starter vocabulary work as well. No curated list limits the goals a learner can enter.
