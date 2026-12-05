# Prepare hackathon project

> This is a hackathon project.&#x20;
>
> First step, read the project files and setup the project so we can start development.
>
> You need to create the required files, like AGENTS.md file and add the required rules to prepare the project deliverables as we go.
>
> Beside the information files, here are other information about the project that maybe helpful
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
>
> - For decisions log, I'll export and add them manually, just create a directory `sessions` and I'll add the files into it.
> - For `.worklog/README.md`  make sure to add instructions to AGENTS.md on how to format the decisions, and to automatically add them while we go. Don't add trivial decisions like adding a button to a page, or change element color, make it only records the decisions that have a meaning on the project direction, and to keep it under 200 lines.
>
> Don't start the development or install any packages, just prepare the project files/directories.&#x20;

<details><summary>4 previous messages</summary>

> I’ll read the starter kit and repo first, then set up the files for tracking decisions and preparing the submission. I’ll keep this step to documentation and directories.
>
> <details><summary>Explored a list</summary>
>
> - Listed files in `.agents`
>
> </details>
>
> The starter kit already includes the brief, skill graph, stack table, and work-log template. I’ll preserve those files and add instructions for logging decisions as they happen and checking the submission requirements as the project develops.
>
> <details><summary>Created a file, edited a file, explored a search</summary>
>
> - Wrote `./AGENTS.md` (+50 -0)
>
> <details><summary>Explored a search</summary>
>
> - Searched for `^## |Decision:|under 200|sessions/` in `AGENTS.md`
>
> </details>
>
> - Wrote `./AGENTS.md` (+1 -1)
>
> </details>
</details>

Created [AGENTS.md](./AGENTS.md) with the hackathon rules, the five core capabilities, and the submission checklist. It directs agents to record significant decisions as they happen, link them to commits with `Decision:` trailers, and keep [the work log](./.worklog/README.md) under 200 lines. Routine UI and styling changes stay out of the log.

Created an empty `sessions/` directory for your manual exports. Git will track it once it contains a file.

The starter kit is unchanged. No development or package installation was performed.
