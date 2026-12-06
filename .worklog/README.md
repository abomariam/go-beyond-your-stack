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
