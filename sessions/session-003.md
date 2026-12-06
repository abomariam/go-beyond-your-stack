# Plan learning path product

> Let's get start on the product specification.
>
> I'm thinking of creating a web app, it'll contain a chat window where the user can enter his goals, and the main content will contains a list of the tasks, with two buttons (Done, Skip) and record the user progress.
>
> Do you think this plan match what is required?! or you'd suggest a better approach?!
>
> Also, add to the plan the initial vision of how we'll build this system, just the main components and how they will interact with each other.
>
> And list scenarios/examples/use cases we can use to test our system and evaluate it to make sure it works, so list the inputs and outputs.
>
> Prepare the plan only, don't create any files, and ask me for any clarifications or missing details.
>
> I'll re-past the hackathon description for reference.&#x20;
> ```vbnet
> Go beyond your stack
> Build a service that takes a developer's current skills and a goal, such as a role, a project or a new stack, and returns a personal learning path they can work through step by step. You build it with coding agents, in a stack outside your own, in five days.
>
> What you'll build
> Learning paths, built in a stack that's new to you. A few places you could start.
> - A tool that tells you what to skip, because you already know it from another language.
> - An agent that argues with you about the order of the steps.
> - A path that fits into the 20 minutes before standup and still works after a day you missed.
>
> Rules
> - Solo only.
> - Coding agents are required. Use your own tools and subscriptions; a paid plan isn't required.
> - When you apply, pick your home stack from the list. After applications close, we assign how far you move from it: close, medium, or far.
> - At kick-off you get your distance and choose a stack within it. Tell us the stack you built in when you submit.
> - Start after kick-off. You get the full brief and starter kit at kick-off. There’s nothing to prepare before then.
> - Public templates, generators, and libraries are fine. Code you wrote before kick-off isn't, unless it's a public plugin or skill you wrote that other people already use.
> - The full brief and submission questions open at kick-off.
>
> Starter kit
> Everything you need to build and submit is in the starter kit: the full spec, the skill graph, the work log template, and the stack tiers table. Open the starter kit.
>
> Your distance and the stacks you can build in are on your dashboard.
>
> Core capabilities
> Which steps would you take to succeed in a new role, project or stack? Now you can build a solution for it with these five core capabilities.
> - Skill profile: their current skills, experience and goal.
> - Gap analysis: the skills they're missing for that goal.
> - Learning path: the steps to get there, and how long they'll take.
> - Progress check: what's done and what's next.
> - Agent feature: an LLM doing real work in your service.
>
> Extensions
> Done with the five core capabilities? Go further with features of your own, and show each one in your video. Extensions don't add points, but if two shortlisted entries are tied, the one with more extensions wins.
>
> How it's scored
> Judges score every entry the same way. Your video must show the five core capabilities working. Then we score how idiomatic your code is in the stack you built in, and how well your agent feature works, including when an LLM call fails.
>
> What you'll submit
> Your code, the stack you built in, a demo video of up to 3 minutes, a work log, and your agent configuration. The full checklist comes with the spec.
> ```

<details><summary>1 previous message</summary>

> I’ll check the starter graph and project notes so the plan uses examples we can actually test. I’ll keep the specification here in the chat.
</details>

**Yes, I’d keep the chat and task list.** They fit two things a learner wants to do naturally: explain what they want to learn and see what to do next. The change I’d make is to put a short **“Why this path?”** summary above the tasks. A learner should be able to see which skills the app credited, which gaps it found, and how those gaps shaped the first task. That makes the personalization visible and gives the learner a chance to correct it.

## Proposed product experience

Imagine a developer opens the app and types **“I’ve built Express APIs for three years. I want to build my first API in Python with FastAPI.”**

1. **Chat captures the profile.** The app recognizes the goal and asks a focused follow-up, such as “How comfortable are you with Python?” The learner confirms an editable summary of their skills, levels, experience, and goal. They can correct an assumption before it affects their path.
2. **The main panel explains the gaps.** If the learner confirms intermediate REST API experience and no Python experience, the panel shows **Already covered:** REST API fundamentals. **To learn:** Python basics for writing endpoints, then FastAPI routing and validation. The learner can see why there’s no introductory HTTP lesson.
3. **Each task has a finish line and an estimate.** For example, *“Write a Python function that turns a book record into a response dictionary”* could take 20 minutes. The next task, *“Expose that function through `GET /books/{id}` in FastAPI,”* could take 30 minutes. These are practice-time estimates. The learner knows what they should be able to demonstrate before clicking **Done**.
4. **Done and Skip have distinct effects.** **Done** records completion and highlights the next available task. I’d define **Skip** as *defer for now*. A deferred task stays visible, earns no completion credit, and can be resumed. If it blocks later work, the app offers another available task or points back to the prerequisite. A learner who already knows the material can update their profile and see how the path changes.
5. **Chat can change the actual plan.** The learner can say, *“I only have 15 minutes today. Can we make the next step smaller?”* The agent proposes splitting an unfinished task into two exercises with concrete outcomes. The learner previews and accepts the change. Completed work keeps its status, and the panel shows what changed and what comes next. This is the LLM feature I’d demonstrate to judges.

## Main components and how they interact

| Component | Responsibility |
|---|---|
| **React + Inertia workspace** | Shows chat alongside the profile summary, skill gaps, ordered tasks, estimates, and progress. Sends profile confirmations, task actions, and accepted plan changes to Laravel Rust. |
| **Laravel Rust planner** | Compares confirmed skill levels with the target levels for a supported goal. Produces a baseline path, orders prerequisites, and determines which task is next. The starter graph supplies skill IDs and parent relationships. We would define goal requirements, learning order, and baseline exercises separately because the graph doesn’t contain them. |
| **LLM integration** | Turns a learner’s message into a proposed profile or a change to unfinished work. The backend checks that the proposal covers the intended skill, respects prerequisites, and preserves completed work before showing it for acceptance. |
| **PostgreSQL** | Stores the confirmed profile, goal, tasks, and progress. Stable task IDs let completed work survive a refresh or a revision elsewhere in the path. |

For a first visit, the flow is **describe goal → confirm profile → calculate gaps → display and save path**. For a later chat request, it is **load current path → propose a change → preview → accept and save**. If the LLM is unavailable during onboarding, the learner can enter the same profile fields directly and get the baseline path. If it fails during a revision, the existing path stays usable and the learner can retry.

## Acceptance scenarios

These are proposed test cases with observable outputs.

| Scenario | Input or action | Expected output |
|---|---|---|
| **Vague goal** | “I want to get better at backend development.” | Chat asks what the learner wants to build or which role or stack they want to target. The learner can select a supported goal before a path is created. |
| **Personalized first path** | Three years using Express, intermediate REST API skills, new to Python. Goal is a FastAPI API. | The saved profile reflects those inputs. REST fundamentals appear as covered. Python and FastAPI appear as gaps, with an estimated Python exercise before the first FastAPI exercise. |
| **Same goal, different learner** | Same FastAPI goal, but the learner already meets the Python and REST target levels. | The first task starts with FastAPI routing. The introductory Python exercise is absent. If the learner meets every target, the app reports that the goal’s skill requirements are already covered. |
| **Persistent progress** | On a three-task path, click **Done** on task one twice, then refresh. | Progress reads **1 of 3 done**. Task one stays complete, and the next available task is highlighted. |
| **Skip a prerequisite** | Defer the Python task while the FastAPI task depends on it. | The Python task appears as deferred. The completed count stays at zero. The dependent task shows what blocks it, and the learner can resume Python. |
| **Successful agent call** | Complete task one, then ask to split a 30-minute unfinished task into two 15-minute sessions. | A live LLM call returns two exercises that together cover the original outcome. Accepting replaces the unfinished task, keeps task one complete, and highlights the first new exercise. Declining keeps the original path. |
| **Failed agent call** | Trigger a provider timeout during that same revision request. | The UI explains that the revision could not be generated and offers retry. The saved tasks and progress survive refresh, and **Done** and **Skip** still work. |
| **Goal changes after progress** | Finish the Python exercise, then switch from a FastAPI goal to another supported goal that also requires that exercise. | The revised path retains the shared exercise as complete, removes FastAPI-only tasks from the active list, and identifies the first gap for the new goal. |

**For the five-day build, I’d start with two supported goals that share a skill**, such as a FastAPI API and a Flask API. That gives us a credible way to demonstrate both personalization and progress after a goal change. The three-minute demo can follow one learner from their opening sentence through a completed task, an accepted agent revision, and a failed call.

**Three clarifications would settle the MVP scope:**

1. Do you like the two curated API goals for the first version, or is there a different learner or goal you want the demo to center on?
2. When you picture someone clicking **Skip**, do you mean *come back later* or *I already know this*? That choice changes how we calculate progress and unlock later tasks.
3. Is returning in the same browser enough for the demo, or do you want learners to sign in and resume from another device? I’d start with same-browser persistence.

> 1. The two curated API goals are just examples, the app should be flexible to build a plan from -> to any stack/skills.
> 2. By skip I mean the user says I already know this. I got this requirements from the original specs, are it there or I misunderstood it?!
> 3. We don't want to build an authentication, but for each conversation/plan we should have a unique ID so the user can revisit it again to continue marking his progress, so we can have multiple plans for multiple goals.

You read the brief correctly. It suggests *“a tool that tells you what to skip, because you already know it from another language.”* That’s an example of personalization. The required capabilities are to identify skill gaps, build a learning path, and show what’s done, what comes next, and what happens when the path changes. A **Skip** button is optional. Your interpretation fits the brief, and I’d label the button **Already know this** so learners understand exactly what clicking it means.

## Revised product specification

**A developer describes what they know and what they want to learn. The app creates a personal learning plan with its own revisit link.** The learner can create another plan for a different goal and return to either one without signing in.

| Part of the experience | Proposed behavior |
|---|---|
| **Start a plan** | The learner can describe any combination of current skills and a goal in plain language. A goal can be a stack, a role, or something they want to build. If the goal is too broad to plan against, chat asks a focused question. |
| **Confirm the profile and gaps** | The app summarizes the learner’s skills, levels, experience, and goal. It shows which skills transfer and which still need work. The learner can correct the summary. The starter skill graph provides a shared vocabulary, and the planner can propose skills outside it. |
| **Work through the path** | The main panel shows ordered tasks. Each task names a concrete outcome, an estimated duration, and any prerequisite. The next available task is highlighted. |
| **Record progress** | **Done** means the learner completed the exercise. **Already know this** means they report that they can already achieve its outcome. Both satisfy that task’s prerequisite for later work. The summary keeps them distinct, for example **2 completed · 1 already known · 3 remaining**. |
| **Revise and return** | Chat can adjust unfinished work when the learner adds context or changes the goal. The app previews the revision and preserves progress for outcomes that still apply. Each conversation and its plan share one unique, unguessable link. Starting a new plan creates a separate link and progress record. |

I’d apply **Already know this** to the **specific task outcome**. For example, a learner who already knows how to define a FastAPI route can move past routing while still receiving a request-validation exercise. That gives the button a predictable effect and avoids crediting an entire framework from one click.

## How the components interact

1. **React and Inertia** present the chat, the editable profile summary, and the task list. Opening a plan link loads that conversation and its current progress.
2. **The Laravel Rust backend** sends the learner’s goal, confirmed skills, and relevant starter-graph entries to the **LLM**. The LLM proposes the skills needed for this particular goal, explains which existing skills transfer, and drafts ordered exercises with estimates. This is what lets the app handle open-ended goals without maintaining a catalog of predefined paths.
3. **The backend validates the proposal** before saving it. For example, every task must address a gap, have a positive estimate, and reference valid prerequisites with no circular dependencies. For revisions, the backend preserves recorded progress and shows the learner what would change.
4. **PostgreSQL** stores the conversation, profile, goal, tasks, and progress under the plan ID. Clicking either progress button writes directly through the backend, so progress tracking works even when the LLM is unavailable. With no accounts, anyone holding the link can revisit and update that plan.

One change follows from supporting arbitrary goals. If the **first** LLM call fails, we can save the learner’s input and offer **Retry**. We can’t promise a meaningful baseline path for every possible goal before one has been generated. If a **later** call fails, the saved path remains usable.

## Acceptance scenarios

| Scenario | Input or action | Expected output |
|---|---|---|
| **Transfer between stacks** | “I’ve built Laravel REST APIs for three years. I want to build one with FastAPI. I’m new to Python.” | The profile captures the experience. The path credits REST fundamentals, identifies Python and FastAPI gaps, and orders the exercises with time estimates. |
| **Open-ended project goal** | “I know SQL and Python. I want to build my first command-line tool in a language outside the starter graph.” | Chat asks which language the learner wants to use. After confirmation, it can include that language and CLI-specific outcomes in the plan without requiring a predefined goal. |
| **Already know a prerequisite** | Click **Already know this** on “Define a FastAPI route.” | Routing is recorded as already known. A dependent exercise becomes available. Request validation remains a gap, and the completed-exercise count stays the same. |
| **Revisit and isolate plans** | Create plan A for FastAPI and plan B for a CLI. Complete one task in A, close both tabs, then reopen each link. | Each link restores its own conversation, goal, and task list. Only A shows the completed task. |
| **Successful agent revision** | After finishing the first task, say “I have 15 minutes per session. Break up the next exercise.” | The agent proposes smaller exercises that together cover the same outcome. Accepting updates the path and highlights the next exercise. The first task stays complete. |
| **Failed agent call** | Trigger a timeout once during initial generation and once during revision. | The first attempt preserves the input and offers retry. The second preserves the existing path and progress. The learner can still mark tasks. |

**One product question remains:** should a *new* plan optionally reuse the skill profile from an existing one? I’d offer **Start another plan with these skills** on the current plan page. It would copy the confirmed profile, ask for the new goal, and give the new plan its own link and independent progress.

> Great, let's create a `docs` directory, store the details of this plan into it.
> Then split this plan into smaller steps, each of these steps represents a full working product that can be tested, for example, the first step should be to create the frontend, the second step to connect it to the backend, the third one to make the chatbot works with real LLM, fourth the backend list the plan tasks, fifth the backend store the user progress, sixth the user can alter his plan in the middle ... etc. These are just suggestions, you don't need to use them as they are, just make sure that each step can be a standalone technical step, or use case that we can work on and test independent from the other steps. And don't make too many steps, keep them around 10 steps.
> Create a separate file for each of these steps, and add all the required details into it.

<details><summary>4 previous messages</summary>

> I’ll create the product specification and a set of milestone files under `docs/`. Each milestone will define a usable outcome, what it depends on, and how to test it on its own.
>
> <details><summary>Created 5 files, ran a command</summary>
>
> - Ran `git log -4 --format='%h %as %s'`
> - Wrote `./docs/01-workspace.md` (+23 -0)
> - Wrote `./docs/02-plan-links.md` (+22 -0)
> - Wrote `./docs/03-skill-profile.md` (+20 -0)
> - Wrote `./docs/04-chat-intake.md` (+22 -0)
> - Wrote `./docs/README.md` (+46 -0)
>
> </details>
>
> The roadmap now separates link-based plans, editable profiles, and live chat intake. I’m adding acceptance cases for the harder behaviors, including how “Already know this” unlocks work and how a revision preserves progress.
>
> <details><summary>Created 5 files, edited 4 files, ran a command</summary>
>
> - Wrote `./docs/05-gap-analysis.md` (+23 -0)
> - Wrote `./docs/06-learning-path.md` (+21 -0)
> - Wrote `./docs/07-progress.md` (+22 -0)
> - Wrote `./docs/08-plan-revisions.md` (+22 -0)
> - Wrote `./docs/09-recovery.md` (+34 -0)
> - Wrote `./.worklog/README.md` (+36 -0)
> - Wrote `./README.md` (+2 -0)
> - Ran `python3 - <<'PY'
> import re
> from pathlib import Path
> from urllib.parse import unquote
> root = Path('docs')
> index = (root / 'README.md').read_text()
> steps = sorted(root.glob('[0-9][0-9]-*.md'))
> assert [p.name[:2] for p in steps] == [f'{n:02}' for n in range(1, 10)]
> for p in steps:
>     s = p.read_text()
>     assert p.name in index and all(h in s for h in ('**Outcome.**', '**Starting point.**', '## Build', '## Verify in isolation', '| Expected output |')), p
> for p in root.glob('*.md'):
>     s = p.read_text()
>     for link in re.findall(r'\[[^\]]+\]\(([^)]+)\)', s):
>         assert (p.parent / unquote(link.split('#')[0])).exists(), (p, link)
>     assert s.endswith('\n') and not any(line.endswith(' ') for line in s.splitlines()), p
> print('All nine milestone files are indexed, include acceptance criteria, and have valid local links.')
> PY`
> - Wrote `./docs/03-skill-profile.md` (+1 -1)
> - Wrote `./docs/08-plan-revisions.md` (+1 -1)
>
> </details>
</details>

Created the [product specification and roadmap](./docs/README.md) and **nine milestone files**. Each defines a working learner-facing outcome, its starting state, and test inputs with expected outputs.

| Milestone | What you can test |
|---|---|
| [01 · Explore the workspace](./docs/01-workspace.md) | Walk through a sample path and try **Done** and **Already know this**. |
| [02 · Start and revisit plans](./docs/02-plan-links.md) | Open a saved conversation in another browser using its unique link, without signing in. |
| [03 · Confirm the skill profile](./docs/03-skill-profile.md) | Enter, correct, and save skills, levels, experience, and a free-form goal. |
| [04 · Describe a goal in chat](./docs/04-chat-intake.md) | Have a real LLM ask a clarifying question and produce an editable profile. |
| [05 · Understand the gaps](./docs/05-gap-analysis.md) | Compare two learners pursuing the same goal and see why their gaps differ. |
| [06 · Generate the learning path](./docs/06-learning-path.md) | Generate and reopen ordered exercises with time estimates and finish conditions. |
| [07 · Record and resume progress](./docs/07-progress.md) | Mark an outcome, unlock its dependent task, and resume with accurate counts. |
| [08 · Revise a path in progress](./docs/08-plan-revisions.md) | Change pace or goal, preview the revision, and preserve progress on retained outcomes. |
| [09 · Recover from a failed call](./docs/09-recovery.md) | Force a provider failure, retry safely, and rehearse the three-minute demo. |

I placed manual profile confirmation before live chat so that profile storage can be tested independently and learners have a fallback during an outage. Cross-plan profile copying remains an open enhancement. Each new plan has its own link and progress.

Verified all nine milestone files are indexed and their local links resolve. The changes are documentation only.

The [work log](./.worklog/README.md) records the three product decisions. For the documentation commit, use these trailers:

```text
Decision: D2
Decision: D3
Decision: D4
```

> You created too many Decisions in one commit, you can remove these and add them later when we implement them. You can keep track of them inside the related milestone plan file.

<details><summary>1 previous message</summary>

> I’ll move the three planning decisions into their milestone files and update the roadmap so the work log only records the implemented stack decision.
</details>

Removed the three planning entries from the [work log](.worklog/README.md). It now contains only D1, the implemented stack decision.

The rationale stays with the milestones for [plan links](docs/02-plan-links.md), [open-ended goals](docs/05-gap-analysis.md), and [“Already know this” progress](docs/07-progress.md). Each choice can receive the next available decision ID when it is first implemented. This planning change needs no decision trailers.
