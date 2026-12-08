# Browser UI

Laravel selects React pages through Inertia. [`js/app.tsx`](js/app.tsx) mounts the app, and [`css/app.css`](css/app.css) contains shared Tailwind design tokens, typography, and controls. See the [Rust HTTP contract](../src/README.md#http-contract).

- [`NewPlan.tsx`](js/pages/NewPlan.tsx) saves the opening message and navigates to its bearer link. [`SavedPlan.tsx`](js/pages/SavedPlan.tsx) resolves the plan token from the URL fragment, loads its saved state, and applies snapshots in version order. Its top bar groups **Your goals** and **New plan** in the shared [header](js/AppHeader.tsx).
- The [coaching chat](js/chat/README.md) automatically starts a ready conversation and handles questions, profile corrections, changes to the path, and retry. The [profile summary](js/profiles/README.md) and progress sit above the exercises.
- The [learning path panel](js/learning-paths/README.md) shows the current exercises and next action. On desktop, chat stays visible in the right rail. On narrow screens, **Open conversation** moves focus to chat.
- [`Workspace.tsx`](js/pages/Workspace.tsx) uses [browser-local goal links](js/goalHistory.ts) and bearer-scoped summaries to restore recent plans. Opening a saved plan address adds it to that browser's list. Clearing site data removes the local list.
- [`Welcome.tsx`](js/pages/Welcome.tsx) displays database readiness via `GET /api/readyz`.

Run `docker compose exec app npm run types:check` and follow the [browser walkthrough](../docs/README.md#verify-the-workspace). Verify the conversation, focus order, progress actions, the overview layout, and reopening a plan on desktop and at 375 CSS pixels.
