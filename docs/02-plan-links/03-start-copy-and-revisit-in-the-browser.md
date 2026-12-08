# 3. Start, copy, and revisit in the browser

**Review outcome.** A learner can open **New plan** from the sample, save a goal, and copy a link that opens the same conversation in a private browser window. Begin with the working [create and read endpoints](02-create-and-resolve-plan-links.md) and the existing [Inertia and React setup](../../resources/README.md).

## Routes, pages, and state ownership

| Planned file | Responsibility |
|---|---|
| `src/routes/web.rs`, `src/http/handlers/plans.rs` | Register `GET /plans/new` and `GET /plans/view` before the web fallback. Render `NewPlan` and `SavedPlan` respectively using `inertia::render` and the existing shared props. Both URLs can render without credentials. |
| `resources/js/pages/Workspace.tsx` | Add a visible **New plan** link to `/plans/new` beside the sample heading so it is reachable before and after trying the scripted goal. |
| `resources/js/pages/NewPlan.tsx` | Default-export `NewPlan`. Own the opening text, submission-in-progress flag, field validation message, and send failure. Use a labeled textarea and native submit button. |
| `resources/js/pages/SavedPlan.tsx` | Default-export `SavedPlan`. Read the current fragment, load the transcript, render its state, and handle copying the URL. Use a TypeScript message shape of `{ role: string; body: string }`. Render message bodies as React text, preserving line breaks. |
| `tests/plan_links.rs` | Add Inertia route checks for both pages. Follow the component-name assertions in `tests/workspace.rs`. Keep the transcript and clipboard walkthrough in the browser contract. |

Use the installed React, TypeScript, Inertia, and Tailwind packages. Native `fetch`, `AbortController`, and the browser Clipboard API cover the new interactions.

## The learner’s flow

1. **Submit a goal.** Send JSON to the same-origin `POST /api/plans` using the task 2 field `openingMessage`. Guard against repeat activation while the request is pending. Show a `422` error next to the textarea and associate it with the field. For a server or network failure, retain the typed text and allow another submission. On `201`, navigate to the returned relative `planUrl` with `window.location.assign(planUrl)`.
2. **Open the link.** On mount, read `window.location.hash`. A URL shaped like `/plans/view#<token>` loads the `SavedPlan` page with `GET /plans/view`. Send a same-origin `GET /api/plans/current` with the fragment value, minus its leading `#`, in `Authorization: Bearer <token>`. Access browser globals after mount. Remember successfully opened links in the [browser goal history](../../resources/README.md#goal-history).
3. **Switch conversations.** Subscribe to `hashchange` so pasting another saved link into the same tab or using browser Back reloads the right transcript. Clear the old messages and copy confirmation when the fragment changes. Abort the previous fetch and ignore stale completions, including errors. Clean up the request and listener on unmount.
4. **Read the transcript.** During the lookup show a loading state. On success, show the saved opening message with the **Learner** label, a **Learning path** heading, and “Your learning path hasn’t been generated yet.” An absent fragment or API `404` shows **Plan not found** with a **New plan** link. For a network or server failure, show **Retry** and fetch again for the current fragment. A read retry only calls the GET endpoint.
5. **Copy or start again.** On the loaded page, provide **Copy plan link** and **New plan**. Explain that anyone with the link can access the plan. On a button press, copy the absolute URL with its fragment using `navigator.clipboard.writeText`. Announce success only once the write resolves. If the API is unavailable or rejects the write, show a labeled, selectable read-only URL for manual copying. **New plan** opens a fresh form.

## Browser acceptance

Use synthetic data and the [Compose setup](../../README.md#local-development). Run these checks with the API and page routes together.

| Action | Evidence to review |
|---|---|
| Open `/`, select **New plan**, submit whitespace, then enter “Learn FastAPI.” | The form identifies the invalid field. The successful submission navigates to the saved link, shows one learner message and the pending path, and offers a copy action. Reload restores the transcript. |
| Copy the FastAPI link. Use **New plan** to start “Build a CLI” in the same browser. Open the copied FastAPI link in a private window. | Each link shows exactly its own message. The private window opens directly to FastAPI. |
| In one tab, switch between both fragments, including with Back. Use network throttling so the first read can still be pending. | The selected conversation wins even when the earlier request finishes last. Previous messages and copy feedback clear on each switch. |
| Open the bare `/plans/view` URL and a link with a well-formed, unissued token. Separately, interrupt the transcript fetch, restore the connection, and select **Retry**. | Missing links lead to **New plan** and expose no transcript. A transient failure recovers the original conversation. |
| Deny clipboard access. Repeat the create and copy flow by keyboard and at 375 CSS pixels. | The fallback field contains the full selectable link. Labels, validation, copy feedback, and buttons remain reachable. |
| Inspect network request URLs during a fresh visit and reload. Check a synthetic visit against the Compose app logs and the decoded database session payload for that visit. | The requested URLs are `/plans/view` and `/api/plans/current`. The fragment is absent from server request URLs, logs, and stored session values. Report only pass/fail when checking for the issued token. The default test harness uses memory sessions, so this check uses the running app. |

Run `docker compose exec app npm run types:check` and `docker compose exec app cargo test --locked`. Also check the goal history at `/` and the connection check at `/setup`. Update the [local walkthrough](../../README.md#local-development), [Rust route table](../../src/README.md#http-contract), [browser contract](../../resources/README.md), and [test contract](../../tests/README.md) with the behavior verified in this task.
