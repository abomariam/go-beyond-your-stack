# Go beyond your stack

`README.md` contains the hackathon brief and submission checklist. `STACK_TIERS.md` maps home stacks to distance tiers, `skills.json` is the starter skill graph, and `.worklog/README.md` is the decision log.

## Hackathon rules

- Work solo with a coding agent. Begin project work and make the first submission-repository commit after kick-off.
- Use the participant's selected stack from the options assigned on the Proxify dashboard. Check `STACK_TIERS.md` against the assignment and use the chosen stack's conventions. Record the stack once the participant has selected it.
- Public templates, generators and libraries are allowed. Exclude the participant's pre-kick-off code unless it is their public plugin or skill already used by others.
- Use the participant's own public repository for submission. Preserve Git history and avoid squashing, rebasing or force-pushing.
- Keep credentials, tokens and `.env` values out of the repository, logs and stored service data. Exclude client code and data from the repository, examples and demo.

## Build and verify

- **Skill profile.** Store the developer's skills, levels, experience and goal (a role, project or new stack).
- **Gap analysis.** Identify missing skills for the goal using `skills.json` as the starting graph. The brief allows adding or removing skills.
- **Learning path.** Produce ordered steps for closing the gaps, with time estimates.
- **Progress check.** Show completed steps, what's next and what happens to progress when the path changes.
- **Agent feature.** Give the LLM a task that changes the learning experience. Verify that behavior with a successful call and with a failed call.

Prioritize the five core capabilities before extensions. Keep `README.md` current with the chosen stack and verified local run instructions for the selected interface.

## Maintain module contracts

- When replacing or removing a feature, delete its superseded code, components, routes, API handlers, fixtures, tests, and documentation. Keep shared code that still serves an active feature. Do not add compatibility shims, migration paths, or legacy fallbacks unless explicitly requested.

Read the relevant module README before changing code. For a change that crosses module boundaries, read each affected contract.

| Module | Contract |
|---|---|
| Rust application and HTTP routes | [src/README.md](src/README.md) |
| React, Inertia, and browser assets | [resources/README.md](resources/README.md) |
| PostgreSQL schema, migrations, and seeders | [database/README.md](database/README.md) |
| Integration tests and verification | [tests/README.md](tests/README.md) |

- Update the affected READMEs in the same change when module structure, interfaces, behavior, rules, or verification steps change. Add a README when introducing a main module.
- Describe the current implementation and the reasons behind choices a future agent needs to understand. Link material decisions to the relevant entry in [the work log](.worklog/README.md). Link shared contracts across modules and update both sides when a shared interface changes.
- Keep claims grounded in the code and verified behavior. Record planned work as planned, and keep credentials and personal data out of the contracts.

## Maintain the decision log

- Automatically update `.worklog/README.md` when a decision materially shapes the project. Examples include stack and architecture choices, the data model, how the path adapts, LLM responsibilities and failure handling, and consequential testing or scope trade-offs. Skip routine implementation, such as adding a button, changing a color or making a small refactor.
- Add the entry as soon as the choice is made, in the same commit as its first implementation or in an earlier commit. Make the edit during the work that produced the decision, even if the participant will commit it later. Assign sequential IDs (`D1`, `D2`, …) to real decisions. Replace the placeholder block with the first real entry and delete the sample. Use the template below for subsequent entries.
- Use the format in `.worklog/README.md`. Keep each field to a few lines and record at least two options actually considered. Describe where the participant directed or corrected the agent when that happened. Update commits and retrospective details as they become available. Keep personal details out of the log.

  ```markdown
  ### D<n>. <Decision title>

  - **When:** Day <1–5>
  - **Area:** <project area>
  - **Context:** <problem or question>
  - **Options considered:** <at least two alternatives>
  - **Choice:** <chosen approach>
  - **Why:** <rationale and trade-offs>
  - **Agent's role:** <agent contribution and participant direction>
  - **Commits:** <short hashes of tagged commits once available>
  - **Looking back:** <retrospective when available>
  ```

- Keep the entire file under 200 lines. Check with `wc -l .worklog/README.md` after each update and condense entries as needed while retaining their rationale and traceability. Fill in the build summary as details are confirmed. Before submission, remove any remaining example and verify decision trailers and log history with the commands in the template.

## Decision trailers in commits

- Before committing, review the staged changes against the work log and identify every decision the commit implements.
- Add one `Decision: D<n>` trailer per applicable decision. For example, use `git commit -m "<subject>" --trailer "Decision: D1"` for a commit that implements D1. Repeat `--trailer` for additional decision IDs.
- After committing, use `git log -1 --format='%(trailers:key=Decision,valueonly)'` to verify the expected IDs. Record the commit's short hash in the work log in a subsequent update.
- If the participant will commit, include the exact trailer lines in the handoff.

## Prepare the submission

- Use the checklist and deadline in `README.md`. Confirm the public repository is accessible, the service can run from the documented instructions, and the submitted stack matches the build.
- Show all five core capabilities running on screen in a screen recording of up to three minutes. Show any extensions included in the submission. Submit the hosted video link through the Proxify Hackathons app.
- Include the agent configuration used in the repository. The participant will export and add session logs manually under `sessions/`. Leave export and placement to the participant. Before submission, check that included logs have been cleared of paths, emails, account IDs and secrets.
