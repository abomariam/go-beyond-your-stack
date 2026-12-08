# Browser UI

`resources/` owns the React pages, styles, and HTML shell. Laravel routes select pages through Inertia, a choice made with the Laravel Rust scaffold in [D1](../.worklog/README.md#d1-run-laravel-rust-with-compose-and-laravel-dev).

## Structure and current behavior

- [`js/app.tsx`](js/app.tsx) initializes Inertia and reloads the current page when Laravel sends its development restart event.
- [`views/app.html`](views/app.html) provides the HTML shell and loads the Inertia entry point and current page through Vite. [`css/app.css`](css/app.css) is the Tailwind entry point.
- [`js/pages/Workspace.tsx`](js/pages/Workspace.tsx) lists saved goals at `/` and opens the same saved plan page used by copied links.
- **New plan** opens [`NewPlan.tsx`](js/pages/NewPlan.tsx) at `/plans/new`. The form submits the opening message with chat enabled to `POST /api/plans`, retains typed input on failure, and navigates to the returned link to start the [intake conversation](js/intake/README.md).
- [`SavedPlan.tsx`](js/pages/SavedPlan.tsx) renders the shell at `/plans/view`. It reads the URL fragment in the browser and sends the token in the bearer header to `GET /api/plans/current`. Each fragment gets a fresh conversation component. Switching fragments or using Back clears the previous transcript, profile draft, and copy feedback and cancels pending requests. See [D4](../.worklog/README.md#d4-resolve-plan-links-by-token-digest).
- The [saved profile module](js/profiles/README.md) owns the saved snapshot and editable draft. It reuses the same form for assistant proposals and manual entry. The form suggests catalog names from Inertia, accepts custom text, and saves through a same-origin bearer PUT. Confirmation switches to review. Cancel discards edits, and a version conflict keeps the draft until the learner chooses to load the latest saved profile. See the [HTTP contract](../src/README.md#http-contract) and [D5](../.worklog/README.md#d5-store-one-confirmed-profile-per-plan).
- Once a profile is confirmed, the same conversation accepts coaching messages and displays saved analysis under [**Why this path?**](js/gaps/README.md). The learner starts or reruns analysis through chat. Loading the page restores the result and checks any pending turn without starting a new model request.
- The first analysis also starts the [saved learning path](js/learning-paths/README.md). The page shows the server’s task order, counts, and next available exercise. It saves **Done** and **Already know this** through the bearer API. A path based on an earlier profile or analysis remains visible in read-only mode.
- Chat can propose a replacement path. The browser displays the saved and proposed goal, pacing, and progress before acceptance. Earlier paths and retired completed work remain visible after acceptance.
- [`js/pages/Welcome.tsx`](js/pages/Welcome.tsx) renders `/setup` and requests the same-origin `/api/readyz` endpoint on mount and when the user retries. It shows checking, connected, or unavailable and aborts an outstanding request when the page unmounts. [`js/pages/Error.tsx`](js/pages/Error.tsx) renders the Inertia error status and message from Laravel.

## Shared styles

[`css/app.css`](css/app.css) defines the semantic Tailwind colors, body and display fonts, panel radius, and shadow. Use the shared page and section titles, panels, buttons, text links, and form controls across feature modules. [`AppHeader.tsx`](js/AppHeader.tsx) gives every page a consistent way back to the dashboard. See [D17](../.worklog/README.md#d17-give-saved-goals-a-progress-dashboard-and-share-the-app-theme).

## Goal history

[`goalHistory.ts`](js/goalHistory.ts) remembers plan links and their labels in local storage for the current browser profile and app origin. Creating a plan adds its opening message. Successfully opening a link adds it if needed and refreshes its label from the confirmed profile when available. Clearing site data removes the local list. Opening a copied link rebuilds its entry. See [D16](../.worklog/README.md#d16-list-saved-goals-in-the-learners-browser).

The homepage loads each remembered plan’s [bearer-scoped summary](../src/README.md#http-contract) and sorts by the saved creation time. [`GoalCard.tsx`](js/GoalCard.tsx) displays path status, task totals, estimates, and the full text of the next actionable exercise. Progress includes done and already-known tasks, with the two counts shown separately. The dashboard’s completed-task total counts practiced exercises. When a summary read fails, the browser keeps the saved label and offers to retry.

## Working rules

- Keep component filenames aligned with the names passed to `inertia::render`. Update React prop types alongside changes to Rust handlers or shared props. See the [backend contract](../src/README.md#http-contract).
- Use same-origin requests for Laravel endpoints. `APP_URL` is the browser's Laravel origin, and `DEV_ASSET_ORIGIN` is the browser's Vite origin. [`vite.config.ts`](../vite.config.ts) uses them to configure asset URLs, CORS, and hot reload when host ports change.
- Run `docker compose exec app npm run types:check` for TypeScript changes. Verify the homepage with the [goal history walkthrough](../docs/01-workspace.md). At `/setup`, verify the connection status and retry behavior. Use the [local run instructions](../README.md#local-development) to start the app.
- To review saved plans, submit a blank goal and check the inline field error. Create “Learn FastAPI,” copy its link, then create “Build a CLI.” Open the copied link in a fresh browser session and verify its learner message, skill profile, and pending path. At 375 CSS pixels, use the form by keyboard and deny clipboard access to check the selectable link fallback.
- Open a missing link, interrupt a transcript read and retry it, and switch between two plan fragments while a read is pending. The [browser acceptance table](../docs/02-plan-links/03-start-copy-and-revisit-in-the-browser.md#browser-acceptance) covers the expected states and the check for bearer tokens in request URLs, app logs, and database session payloads.
- To review manual confirmation, use **Enter profile manually** on a new plan and follow the [profile browser walkthrough](../docs/03-skill-profile/03-confirm-and-edit-profiles-in-the-browser.md#browser-acceptance). For live chat, follow the [intake walkthrough](../docs/04-chat-intake.md#verify-in-isolation).
- For the confirmed-profile conversation, ask what skills are still needed, ask why a skill transfers, and correct a level in chat. Verify the panel and profile refresh together, then reopen the plan in a private window. See the [gap walkthrough](../docs/05-gap-analysis.md#verify-in-isolation).
- For the path, verify exercise estimates, finish conditions, and prerequisite names after the first analysis. Reopen the saved link and verify that the same exercise is next. See the [path walkthrough](../docs/06-learning-path.md#verify-in-isolation).
- For saved progress, record one exercise as already known and another as done. Reopen the link in a private window to check the counts and next exercise. Check that updating the profile preserves earlier outcomes and removes exercise actions on the outdated path. See the [progress walkthrough](../docs/07-progress.md#verify-in-isolation).
- Ask to split an unfinished exercise into 15-minute sessions, accept the preview, and reopen the plan. Verify that completed work and stable task IDs survive. See the [revision walkthrough](../docs/08-plan-revisions.md#verify-in-isolation).
- For recovery, reproduce a [real provider authentication failure](../README.md#rehearse-provider-failure-locally), record progress, then restore the key and use **Retry assistant**. Verify that the saved message and updated progress remain visible.
