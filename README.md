# Go beyond your stack  

**Build learning paths in an unfamiliar stack**

This repo contains the info to get you started with this challenge and submit your solution.

Questions go to the [#hackathon-2026](https://proxify.slack.com/archives/C0CM2646JDD) channel in the network Slack.

## Your distance and stacks

Your distance (close, medium, or far) and available stacks are on your dashboard in the Proxify Hackathons app. Pick one stack for your solution and start building with it.

## In this repo

The [product specification and nine delivery milestones](docs/README.md) describe the planned learner experience and how to verify each increment.

- **`README.md`**: the one you and your agents are reading now.
- **`skills.json`:** the skill graph, a simplified version of Proxify's skill taxonomy.
- **`.worklog/README.md`:** the work log template.
- **`STACK_TIERS.md`:** the stack tiers table, showing the stacks in each distance for every home stack.

Clone this repo, then copy these files into your own new repository and build there. You can't push to this one. Your first commit in your own repository comes after kick-off.

## What you need

You need git and a coding agent signed in with your own account.

**Never keep a secret.** No keys, tokens or `.env` values in your repo, your logs or the data your service stores.

## The five core capabilities of your solution

All five core capabilities must be shown working on screen in your demo.

| Capability | It must |
|---|---|
| Skill profile | Store skills, levels, experience and goal (a role, a project or a new stack) of users. |
| Gap analysis | List the skills missing for the goal, starting from the skill graph. Additional skills can be added or removed. |
| Learning path | Show the path to achieve the missing skills. |
| Progress check | Tell when a step is done, what comes next, and what happens if the path changes. |
| Agent feature | Show how the use of LLM/agent changes the experience. |

Judges score every entry the same way. Your video must show the five core capabilities working. Then we score how idiomatic your code is in the stack you built in, and how well your agent feature works, including when an LLM call fails.

## Extensions

Done with the five core capabilities? Go further with features of your own, and show each one in your video. Extensions don't add points, but if two shortlisted entries are tied, the one with more extensions wins.

## Interface and running it

- Any interface works: API, command line or UI.
- Your README explains how to run it locally.

### Local development

The project uses Laravel Rust 0.2.0, React with TypeScript and Inertia, Vite Plus, PostgreSQL 18, and Docker Compose.

Copy the environment template to `.env`. Both Compose services read their settings from that local file.

```sh
cp .env.example .env
```

Fill in `POSTGRES_PASSWORD` with a hex password, which you can generate with `openssl rand -hex 24`. Set `APP_KEY` to `base64:` followed by the output of `openssl rand -base64 32`. If you already have a PostgreSQL volume from the earlier setup, reuse its existing password. The earlier app container kept its password and key at `/run/dev-config/postgres-password` and `/run/dev-config/app-key`.

For chat intake, set `OPENAI_API_KEY` in the local `.env`. The app uses `OPENAI_MODEL=gpt-6.2-sol` by default. If you add the key to a running setup, apply it with `docker compose up -d app`. The sample and manual profile entry also work without a provider key.

For local debugging with synthetic messages, set `OPENAI_LOG_RAW_RESPONSE=true` in `.env` and recreate the app with `docker compose up -d --no-build --no-deps app`. Use `docker compose logs -f app` to see the provider response body and the separate validation reason. The response body can contain learning details from the conversation. Set the flag back to false and recreate the app when finished. The flag only takes effect with `APP_ENV=local`.

Run the migrations once, then start the app.

```sh
docker compose run --build --rm app laravel migrate
docker compose up
```

Open the [sample workspace](http://127.0.0.1:8000) and choose **Try the FastAPI book API goal**. Follow **Why this path?** to see how the sample learner's REST experience transfers. Mark exercise A **Already know this**, then mark B and C **Done** as they unlock. **Reset sample** clears practice progress and keeps the conversation open. Reloading returns to goal selection. The [setup page](http://127.0.0.1:8000/setup) checks whether Laravel can query the migrated database and lets you retry.

To save your own conversation, choose **New plan** at the top of the workspace. Enter a goal such as “Learn FastAPI” and select **Start plan**. Answer the intake question or ask the assistant to proceed with what you shared. Review and confirm the profile draft, or choose **Enter profile manually**. Then ask in chat what you still need to learn. The result appears under **Why this path?**. Chat can explain the result, apply a correction such as “My Python level is advanced,” and automatically evaluate again. **Retry assistant** uses the saved message when a reply fails.

The first saved gap analysis automatically generates a learning path. Each exercise shows what to do, how to tell when it’s finished, the time estimate, and any prerequisites. Use **Done** or **Already know this** on an available exercise. Either final outcome unlocks dependent work, and the plan link restores the counts and next exercise. A failed generation leaves the profile and analysis available and offers **Retry path generation**. A newer profile or analysis makes an outdated path read-only and preserves its recorded outcomes.

Ask in chat to change the exercises, pace, or goal. Updated analysis saves as soon as it is ready. **Review path revision** shows the proposed exercises and counts before you accept or decline. Completed work outside the revised goal appears in **Completed work carried forward**, and the earlier path stays available in history. See the [revision walkthrough](docs/08-plan-revisions.md#verify-in-isolation).

Use **Copy plan link** to revisit the conversation, profile, analysis, exercises, and progress in a private window. Anyone with the link can read and update the plan. See the [intake walkthrough](docs/04-chat-intake.md#verify-in-isolation), [gap analysis walkthrough](docs/05-gap-analysis.md#verify-in-isolation), [learning path walkthrough](docs/06-learning-path.md#verify-in-isolation), and [progress walkthrough](docs/07-progress.md#verify-in-isolation).

### Rehearse provider failure locally

Generate a path with a working key, then temporarily replace `OPENAI_API_KEY` in the local `.env` with an invalid value. Recreate the app container to load the change.

```sh
docker compose up -d --no-build --no-deps app
```

Send a chat message from the saved plan. OpenAI rejects the request and the workspace shows **Retry assistant** alongside the saved message. The current path still accepts progress. Restore the working key in `.env`, run the same Compose command, and select **Retry assistant**. See the [recovery walkthrough](docs/09-recovery.md#evaluate-the-integrated-product).

The initial image download and Rust compilation can take several minutes. On subsequent starts, run `docker compose up`. Run `docker compose run --rm app laravel migrate` again when migrations change. React changes hot-reload through Vite on port 5173, and Rust changes trigger a rebuild. If either host port is occupied, choose free ports in `.env` and use the configured app port in the browser.

```sh
docker compose up --build                  # Rebuild after toolchain or dependency changes
docker compose ps                          # Show readiness for the app and database
docker compose exec app cargo build --locked
docker compose exec app npm run types:check
docker compose down                        # Stop while keeping the database and caches
```

PostgreSQL data persists across container rebuilds in the `postgres_data` volume. Keep `.env` local.

## Submission checklist

| Item | What we need |
|---|---|
| Repository | A link to your code in your own public repository. |
| README | Names the stack you built in and explains how to run the service locally. |
| Stack | The stack you built in, entered in the submission form. |
| Demo video | Up to 3 minutes, screen recording only. All five core capabilities running on screen. Host it anywhere (YouTube, Vimeo, Loom) and send the link. |
| Decision log | Your main decisions and why you made them. Use the template, keep it under 200 lines, and be kind to the humans that will read it. |
| Agent files | Your agent configuration as it lives in your repo (for example AGENTS.md, hooks, plugins, a `.claude` folder), plus any session logs your tool keeps. There's no set format. Remove paths, emails and account IDs from your logs before you submit. |
| Git history | Keep it as it is: don't squash, rebase or force-push. |

If your tool keeps no session logs, you can still submit your solution. The downside is that your agentic engineering practice will not be reviewed.

## Where to submit

Submit using the challenge page in the Proxify Hackathons app, **before Wed 9 Dec, 09:00 CET**. Results come on Mon 14 Dec, 12:00 CET.

## Rules reminder

- Solo.
- No client code or client data in your repo, your video or your examples.
- Your first commit comes after kick-off. Public templates, generators, libraries, plugins, and skills are fine; your own earlier code isn't, unless it's a public plugin or skill you wrote that other people already use.
- Build in one of the stacks that was assigned based on your distance tier. Solutions built in a different stack are discarded.
- Deadline: Wed 9 Dec, 09:00 CET.
