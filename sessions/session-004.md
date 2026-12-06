# Break down plan milestone 1

> Read [docs](docs/) plan files.
> Create a new subdirectory, then split plan step #1 into small implementation tasks, and put each of these tasks into its own file.
> Mention as much details as you can for each step, directory structure, file names, design patterns, DB schema/queries, APIs, packages used, class names .. etc. anything that will help me to understand the final outcome of this step.
> Don't make too many steps, and make each of them reviewable, the plan and the generated code.&#x20;
> Plan milestone #1 only, don't plan the other steps yet.
> Don't make any assumptions, always ask for clarifications.

<details><summary>7 previous messages</summary>

> I’ll read the plans and module contracts, then check the repository for details that affect milestone 1. I’ll ask about any unresolved choices before drafting the task files.
>
> Where should the sample workspace open? Today `/` shows the database connection and retry control.
> - Add `/sample` and link to it from the existing welcome page
> - Put the sample at `/` and move the connection check to `/setup`
> - Put the sample at `/` and keep the connection check on that page
>
> How should the scripted chat start and reset? The milestone says selecting a goal shows the example and resetting makes A next again.
> - Start with a goal button, reveal the example on selection, and reset to the revealed path with A next
> - Show the path with A next on load, use a goal button to show the chat exchange, and reset both to their initial state
>
> May I choose the remaining file names, types, sample copy, and component boundaries as implementation proposals? I suggest three task files under `docs/01-workspace/`, each with its own review checks.
> - Yes, use existing packages, type checks, Rust route tests, and manual browser checks
> - Yes, also plan automated tests for the task progress rules
> - I want to specify more of the implementation before drafting
>
> The plans already specify the three exercises, their estimates, and how each action unlocks the next task. I’ll put those details into the task files now and leave the route, reset behavior, and test approach open for your answers.
>
> <details><summary>Ran a command</summary>
>
> - Ran `mkdir -p docs/01-workspace`
>
> </details>
>
> **Where should the sample workspace open? Today / shows the database connection and retry control.**
>
> Put the sample at `/` and move the connection check to `/setup`
>
> **How should the scripted chat start and reset? The milestone says selecting a goal shows the example and resetting makes A next again.**
>
> Start with a goal button, reveal the example on selection, and reset to the revealed path with A next
>
> **May I choose the remaining file names, types, sample copy, and component boundaries as implementation proposals? I suggest three task files under docs/01-workspace/, each with its own review checks.**
>
> Yes, use existing packages, type checks, Rust route tests, and manual browser checks
>
> I’ll write three tasks around your choices. The first moves the connection check to `/setup` and opens scripted chat at `/`. The second renders the sample path. The third adds task actions and resets directly to the revealed path with A next.
>
> <details><summary>Created 3 files, edited a file</summary>
>
> - Wrote `./docs/01-workspace.md` (+10 -0)
> - Wrote `./docs/01-workspace/01-entry-and-chat.md` (+28 -0)
> - Wrote `./docs/01-workspace/02-profile-gaps-and-path.md` (+52 -0)
> - Wrote `./docs/01-workspace/03-progress-and-reset.md` (+35 -0)
>
> </details>
</details>

Split [milestone 1](<./docs/01-workspace.md>) into three implementation tasks under `docs/01-workspace/`. Each ends with a browser-visible result and its own review checks.

| Task | What you can review |
|---|---|
| [1. Open the sample and try the scripted chat](<./docs/01-workspace/01-entry-and-chat.md>) | `/` opens with a goal button. Selecting it reveals the scripted exchange. The database connection check moves to `/setup`. |
| [2. Read the profile, gaps, and three exercises](<./docs/01-workspace/02-profile-gaps-and-path.md>) | The learner sees why REST experience transfers, which Python and FastAPI skills need practice, and why A is next. Each exercise has a finish condition, estimate, and prerequisites. |
| [3. Record progress, finish, and reset](<./docs/01-workspace/03-progress-and-reset.md>) | **Done** and **Already know this** unlock dependent tasks and update separate counts. Reset keeps the exchange visible and makes A next again. |

The files specify proposed code locations, Rust handlers, React components, TypeScript types, state transitions, and verification commands. The sample uses existing packages and local React state, so it requires no new database schema or write API.

This was a documentation-only change. I verified the links and anchors in all four edited or added files.

> Good, let's implement this plan, step by step, and stop after each step for me to review and approve.

<details><summary>4 previous messages</summary>

> I’ll implement task 1, verify the new workspace at `/` and the connection check at `/setup`, then stop for your review before starting task 2.
>
> <details><summary>Created 5 files, edited 3 files, ran 2 commands</summary>
>
> - Ran `node -v && ls ~/.cache/puppeteer && rg --files --hidden ~/.npm /opt/rta /tmp /usr/local/lib -g 'package.json' 2>/dev/null | rg '/(puppeteer(-core)?|playwright(-core)?)/package.json' | head -30 && cat ~/.cache/ms-playwright/.links/* 2>/dev/null | head -c 500`
> - Wrote `./resources/js/pages/Workspace.tsx` (+27 -0)
> - Wrote `./resources/js/workspace/SampleChat.tsx` (+39 -0)
> - Wrote `./resources/js/workspace/sample.ts` (+6 -0)
> - Wrote `./src/http/handlers/mod.rs` (+1 -0)
> - Wrote `./src/http/handlers/workspace.rs` (+5 -0)
> - Wrote `./src/routes/web.rs` (+3 -2)
> - Wrote `./tests/welcome.rs` (+7 -2)
> - Wrote `./tests/workspace.rs` (+11 -0)
> - Ran `ldd /home/abomariam/.cache/puppeteer/chrome-headless-shell/linux-158.0.8127.88/chrome-headless-shell-linux64/chrome-headless-shell | rg 'not found' || true
> ls -al ~/.cache/puppeteer/chrome-headless-shell/linux-158.0.8127.88/chrome-headless-shell-linux64 | head -20
> rg --files ~/.codex ~/.local/share /opt -g 'browsers.json' -g 'puppeteer.js' --hidden 2>/dev/null | head -20`
>
> </details>
>
> Both route tests pass, including the checks that `/` renders `Workspace` and `/setup` renders `Welcome`. The TypeScript check also passes. I’ll now verify keyboard selection, reload behavior, and the setup retry in a browser.
>
> <details><summary>Created a file, edited 8 files, ran a command</summary>
>
> - Wrote `./.worklog/README.md` (+12 -0)
> - Wrote `./README.md` (+2 -2)
> - Wrote `./docs/README.md` (+1 -1)
> - Wrote `./resources/README.md` (+3 -2)
> - Wrote `./resources/js/workspace/README.md` (+7 -0)
> - Wrote `./resources/js/workspace/sample.ts` (+2 -2)
> - Wrote `./src/README.md` (+4 -3)
> - Wrote `./tests/README.md` (+1 -1)
> - Ran `git diff --check && git status --short`
> - Wrote `./resources/js/pages/Workspace.tsx` (+7 -2)
> - Wrote `./resources/js/workspace/sample.ts` (+2 -1)
>
> </details>
</details>

**Task 1 is ready for review.** Open the [sample workspace](http://127.0.0.1:8000/) and select **Try the FastAPI book API goal**. It reveals one labeled, scripted exchange. Reloading restores the goal button. The database connection check is now at [Setup](http://127.0.0.1:8000/setup).

All three Rust integration tests passed, along with TypeScript and formatting checks. In Chromium, I verified keyboard activation, zero network requests on goal selection, reset on reload, and a successful connection retry.

The changes are uncommitted. The commit trailer is `Decision: D2`. I’ll wait for your approval before starting task 2.

> Approved, move to the next step

<details><summary>4 previous messages</summary>

> I’ll implement task 2 so selecting the sample goal reveals the confirmed profile, gap analysis, and three exercises. I’ll check the result at desktop and phone widths, then stop for your review.
>
> <details><summary>Created 3 files, edited 5 files, explored a file, 2 searches, a list, ran a command</summary>
>
> <details><summary>Explored a file, 2 searches, a list</summary>
>
> - Read `./.worklog/README.md`
> - Searched for `sample|scripted` in `README.md`
> - Searched for `"name": "(FastAPI|Laravel|Python|REST API)"` in `skills.json`
> - Listed files in `proxify-workspace-review.cjs`
>
> </details>
>
> - Wrote `./resources/js/workspace/ProfileSummary.tsx` (+36 -0)
> - Wrote `./resources/js/workspace/TaskPath.tsx` (+47 -0)
> - Wrote `./resources/js/workspace/progress.ts` (+25 -0)
> - Wrote `./resources/js/workspace/sample.ts` (+64 -0)
>
> - Wrote `./resources/js/pages/Workspace.tsx` (+22 -13)
> - Wrote `./resources/js/workspace/ProfileSummary.tsx` (+3 -3)
> - Wrote `./resources/js/workspace/SampleChat.tsx` (+5 -0)
> - Wrote `./resources/js/workspace/TaskPath.tsx` (+5 -4)
> - Wrote `./resources/js/workspace/sample.ts` (+26 -5)
>
> - Ran `node /tmp/proxify-task2-review.cjs`
>
> </details>
>
> The browser checks passed at 1280 and 375 pixels. A is the only exercise marked **Next**, B names A as its prerequisite, and C names B. I also verified that keyboard navigation reaches the path and its explanation on the phone layout without horizontal scrolling.
>
> <details><summary>Edited 5 files</summary>
>
> - Wrote `./.worklog/README.md` (+12 -0)
> - Wrote `./README.md` (+1 -1)
> - Wrote `./docs/README.md` (+1 -1)
> - Wrote `./resources/README.md` (+2 -1)
> - Wrote `./resources/js/workspace/README.md` (+6 -2)
>
> </details>
</details>

**Task 2 is ready for review.** Open the [sample workspace](http://127.0.0.1:8000/) and select **Try the FastAPI book API goal**. The workspace shows the confirmed profile and three read-only exercises. **Why this path?** explains how the learner’s Laravel REST experience transfers and why Python and FastAPI need practice.

The path starts at **0 completed, 0 already known, 3 remaining**. A is next at 20 minutes. B requires A and takes 30 minutes. C requires B and takes 15 minutes. Each exercise shows its finish condition.

TypeScript, lint, formatting, and progress-calculation checks passed. I verified keyboard navigation and layout in Chromium at 1280 and 375 pixels.

The changes are uncommitted. The task 2 commit trailer is `Decision: D3`. I’ll wait for your approval before adding task actions and reset in task 3.

> Approved, move to the next step

<details><summary>4 previous messages</summary>

> I’ll implement task 3, then verify both progress actions, prerequisite unlocking, the finished state, and reset at desktop and phone widths. I’ll stop there for your review.
>
> <details><summary>Edited 3 files, ran 2 commands</summary>
>
> - Ran `cat .worklog/README.md tests/README.md && rg -n 'read.only|sample workspace|scripted' README.md docs/README.md && cat /tmp/proxify-task2-review.cjs`
> - Wrote `./resources/js/pages/Workspace.tsx` (+8 -2)
> - Wrote `./resources/js/workspace/TaskPath.tsx` (+38 -11)
> - Wrote `./resources/js/workspace/progress.ts` (+15 -1)
> - Wrote `./resources/js/workspace/TaskPath.tsx` (+7 -2)
> - Ran `node /tmp/proxify-task3-review.cjs`
>
> </details>
>
> The walkthrough passed with desktop keyboard input and emulated phone taps. Marking A **Already know this** unlocked B, finishing B and C produced **2 completed, 1 already known, 0 remaining**, and reset restored A without replaying the chat. The browser recorded no requests during progress updates or reset.
>
> <details><summary>Edited 5 files</summary>
>
> - Wrote `./.worklog/README.md` (+2 -2)
> - Wrote `./README.md` (+1 -1)
> - Wrote `./docs/README.md` (+1 -1)
> - Wrote `./resources/README.md` (+2 -1)
> - Wrote `./resources/js/workspace/README.md` (+4 -2)
>
> </details>
</details>

**Task 3 is ready for review.** In the [sample workspace](http://127.0.0.1:8000/), mark A **Already know this**, then mark B and C **Done** as they unlock. The path finishes with **2 completed, 1 already known, 0 remaining**. **Reset sample** makes A next again and keeps the conversation and profile visible. Reloading returns to goal selection.

Verified with desktop keyboard input and emulated phone taps. Blocked and repeated actions preserved progress. TypeScript, lint, formatting, and all three Rust integration tests passed.

This completes the implementation of milestone 1. The changes are uncommitted. The task 3 commit trailer is `Decision: D3`.
