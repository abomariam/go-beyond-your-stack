# Browser UI

`resources/` owns the React pages, styles, and HTML shell. Laravel routes select pages through Inertia, a choice made with the Laravel Rust scaffold in [D1](../.worklog/README.md#d1-run-laravel-rust-with-compose-and-laravel-dev).

## Structure and current behavior

- [`js/app.tsx`](js/app.tsx) initializes Inertia and reloads the current page when Laravel sends its development restart event.
- [`views/app.html`](views/app.html) provides the HTML shell and loads the Inertia entry point and current page through Vite. [`css/app.css`](css/app.css) is the Tailwind entry point.
- [`js/pages/Workspace.tsx`](js/pages/Workspace.tsx) renders the sample at `/`. The page owns the goal selection and exercise progress for the current visit. The [workspace components and fixture](js/workspace/README.md) supply the scripted conversation, confirmed profile, gap explanations, and interactive learning path.
- **New plan** opens [`NewPlan.tsx`](js/pages/NewPlan.tsx) at `/plans/new`. The form submits the opening message to `POST /api/plans`, retains typed input on failure, and navigates to the returned relative plan link after creation.
- [`SavedPlan.tsx`](js/pages/SavedPlan.tsx) renders the shell at `/plans/view`. It reads the URL fragment in the browser and sends the token in the bearer header to `GET /api/plans/current`. Each fragment gets a fresh conversation component. Switching fragments or using Back clears the previous transcript and copy feedback and cancels its pending read. See [D4](../.worklog/README.md#d4-resolve-plan-links-by-token-digest).
- [`js/pages/Welcome.tsx`](js/pages/Welcome.tsx) renders `/setup` and requests the same-origin `/api/readyz` endpoint on mount and when the user retries. It shows checking, connected, or unavailable and aborts an outstanding request when the page unmounts. [`js/pages/Error.tsx`](js/pages/Error.tsx) renders the Inertia error status and message from Laravel.

## Working rules

- Keep component filenames aligned with the names passed to `inertia::render`. Update React prop types alongside changes to Rust handlers or shared props. See the [backend contract](../src/README.md#http-contract).
- Use same-origin requests for Laravel endpoints. `APP_URL` is the browser's Laravel origin, and `DEV_ASSET_ORIGIN` is the browser's Vite origin. [`vite.config.ts`](../vite.config.ts) uses them to configure asset URLs, CORS, and hot reload when host ports change.
- Run `docker compose exec app npm run types:check` for TypeScript changes. At `/`, use Tab and Enter to select the sample goal. Verify one learner message and one assistant reply appear and that reload restores the button. At `/setup`, verify the connection status and retry behavior. Use the [local run instructions](../README.md#local-development) to start the app.
- After selecting the goal, verify **0 completed, 0 already known, 3 remaining**. A is next (20 min), B requires A (30 min), and C requires B (15 min). Check each finish condition and follow **Why this path?** to the REST credit and the Python and FastAPI gaps. At desktop width the list sits beside chat. At 375 CSS pixels use **Go to learning path** from chat and check that all exercise text fits when scrolling vertically.
- Use **Already know this** on A, then **Done** on B and C as they unlock. Expect **Path finished** and **2 completed, 1 already known, 0 remaining**. **Reset sample** returns to the revealed path with A next. Use **Done** on A to confirm that completion also unlocks B. Repeat with phone touch input and desktop keyboard input. Progress actions and reset run locally.
- To review saved plans, submit a blank goal and check the inline field error. Create “Learn FastAPI,” copy its link, then create “Build a CLI.” Open the copied link in a fresh browser session and verify its one learner message and pending path. At 375 CSS pixels, use the form by keyboard and deny clipboard access to check the selectable link fallback.
- Open a missing link, interrupt a transcript read and retry it, and switch between two plan fragments while a read is pending. The [browser acceptance table](../docs/02-plan-links/03-start-copy-and-revisit-in-the-browser.md#browser-acceptance) covers the expected states and the check for bearer tokens in request URLs, app logs, and database session payloads.
