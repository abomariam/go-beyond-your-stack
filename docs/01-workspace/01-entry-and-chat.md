# 1. Open the sample and try the scripted chat

**Review outcome.** A fresh visit to `/` shows a clearly labeled sample workspace and a goal button. Selecting the goal reveals one scripted learner/assistant exchange. A developer can visit `/setup` to run the existing database connection check. This task is the entry point for [milestone 1](../01-workspace.md).

## Route and file changes

| File | Planned edit |
|---|---|
| `src/routes/web.rs` | Register `route.get("/", workspace::show)` and `route.get("/setup", welcome::show)` in the existing web router, before its fallback. |
| `src/http/handlers/mod.rs`, `src/http/handlers/workspace.rs` | Export a sibling to `welcome`. Implement `pub async fn show() -> Page` with `inertia::render("Workspace", props! {})`, using the same imports and return type as `welcome::show`. |
| `resources/js/pages/Workspace.tsx` | Add the default-exported `Workspace` function component. It owns the initial/revealed state, renders the workspace heading and chat, and provides the main path region that task 2 will fill. |
| `resources/js/workspace/SampleChat.tsx` | Add the `SampleChat` function component. Give it `revealed: boolean` and `onSelectGoal: () => void`. Render the goal button or the labeled transcript according to the prop. |
| `resources/js/workspace/sample.ts` | Define the synthetic sample goal, learner message, and assistant reply. Reuse the goal when task 2 adds the confirmed profile. |
| `tests/welcome.rs`, `tests/workspace.rs` | Move the existing welcome route assertion to `/setup`. Add coverage for the root workspace in the same `#[laravel::test]` harness. Verify each response selects its intended Inertia component so a route swap fails review. |
| `README.md`, `src/README.md`, `resources/README.md`, `tests/README.md` | Update the setup instructions, route table, browser entry points, and coverage to describe the two URLs. Add a short `resources/js/workspace/README.md` for the new feature directory and link it from the browser contract. |

## Interaction and technical boundaries

1. Use the existing Laravel Rust 0.2.0 web group, React, TypeScript, Inertia, and Tailwind. The shell in `resources/views/app.html` loads the page by component name, so the Rust string `Workspace` must match `pages/Workspace.tsx`. Both pages receive the existing shared Inertia props. The sample requires zero feature-specific page props.
2. Start with React-local `useState(false)` for `revealed`. Present a button such as **Try the FastAPI book API goal**. Give the empty main region a short instruction pointing to that button. Use a native button with a visible focus indicator and label the example as scripted before selection.
3. Selecting the goal sets `revealed` to true. Render a fixed pair of messages with visible speaker labels. Suggested learner copy is “I've built REST APIs with Laravel for three years. I want to build my first book API with FastAPI. I'm new to Python.” The scripted reply should credit REST experience and introduce Python functions and FastAPI routing. The transcript is derived from the flag, so repeated selection cannot append duplicates.
4. Keep the existing `welcome::show` → `Welcome.tsx` pairing for `/setup`. That component already fetches `GET /api/readyz` on mount and retry and cancels an outstanding request on unmount. The readiness endpoint owns the existing query against the migrated `users` table. Opening the sample or selecting its goal uses no application SQL, migrations, seed data, provider key, or chat HTTP endpoint.

## Review the change

- Start the app using the [Compose instructions](../../README.md#local-development). Open `/` in a fresh tab. Verify that the goal button appears before the transcript and that keyboard activation reveals both speakers exactly once. Reload to get the initial button again.
- Open `/setup`. Verify the existing connection result and **Check again** behavior. In browser network tools, confirm the readiness request originates from the setup page and selecting the sample goal makes no request.
- Run `docker compose exec app cargo test --locked` and `docker compose exec app npm run types:check`. Check the component identity in the route tests using the Inertia response (the `component` field for a request with `X-Inertia: true`). A status-only assertion would pass if both handlers returned the welcome page.
