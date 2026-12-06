# Work log

Keep this log under 200 lines. Record material decisions alongside their first implementation, using the next sequential ID. Add a `Decision: D<n>` trailer for each applicable decision and record the commit's short hash here. Preserve Git history and keep personal details out of the log.

Check decision trailers and log history before submission.

```sh
git log --grep="Decision: D1" --oneline
git log --oneline -- .worklog/README.md
```

## About your build

| | |
|---|---|
| Stack you built in | Laravel Rust, React with Inertia, PostgreSQL, Docker Compose |
| Interface (API, CLI, UI, other) | Browser UI |
| Coding agent(s) and model(s) | Codex (GPT-6) |
| LLM used in the agent feature | Pending |
| Extensions built, if any | None so far |

## Decisions

### D1. Run Laravel Rust with Compose and `laravel dev`

- **When:** Day 1
- **Area:** Stack and local development
- **Context:** The hackathon assigns Rust, and the demo needs a local browser UI with a simple development workflow.
- **Options considered:** Standalone Axum with a separate React SPA or Laravel Rust with Inertia. For startup, we considered a compiled runtime, `laravel dev` with automated initialization, and `laravel dev` with manual setup.
- **Choice:** Pin Laravel Rust and its React scaffold. Run the app and PostgreSQL in Compose, copy `.env.example` to a local `.env`, apply migrations explicitly, and start the app with `laravel dev`.
- **Why:** Inertia and Laravel's conventions simplify the UI setup, and `laravel dev` provides hot reload. Manual initialization adds a few first-run commands and keeps the Compose setup small.
- **Agent's role:** The agent first proposed Axum. The participant identified Laravel Rust, accepted the beta, chose `laravel dev`, and directed the switch from automated initialization to a manually maintained `.env` and explicit migrations.
- **Commits:** `647cc75`.
- **Looking back:** The first image download dominated setup time on WSL. Compose readiness and a browser check verified Laravel, Vite, and PostgreSQL together.

### D2. Open the scripted sample at the home route

- **When:** Day 2
- **Area:** Workspace entry and sample interaction
- **Context:** The first learner-facing feature needs an entry point while the existing database check is still useful during setup.
- **Options considered:** Keep the connection check at `/` and link to `/sample`, put both on the home page, or move the check to `/setup`.
- **Choice:** Serve the sample at `/` and the connection check at `/setup`. A goal button reveals one fixed conversation in React state.
- **Why:** Learners open directly into the workspace. The synthetic conversation can be reviewed repeatedly without a provider or a saved plan, and developers retain a dedicated readiness screen.
- **Agent's role:** The agent outlined the route and interaction options. The participant chose the two routes and requested that selecting the goal reveal the example.
- **Commits:** Pending.
- **Looking back:** Pending.

### D3. Count practiced and already-known exercises separately

- **When:** Day 2
- **Area:** Learning path and progress
- **Context:** The sample needs to tell learners what remains and which exercise is available next.
- **Options considered:** Treat skipping as deferring the exercise, or record that the learner already knows its specific outcome.
- **Choice:** Count completed, already known, and remaining separately. Both completed and already known satisfy prerequisites. Derive the first eligible exercise from the ordered list and these statuses.
- **Why:** A learner can move past familiar material while the completed count still measures exercises practiced. Blocked exercises count toward the remaining work.
- **Agent's role:** The participant clarified the meaning of skipping during planning. The agent implemented the summary and guarded task updates in two reviewable steps.
- **Commits:** Pending.
- **Looking back:** In the browser walkthrough, marking A already known unlocked B. Completing B and C finished the sample with two completed and one already known. Reset kept the exchange visible.
