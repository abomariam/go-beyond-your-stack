# Browser UI

`resources/` owns the React pages, styles, and HTML shell. Laravel routes select pages through Inertia, a choice made with the Laravel Rust scaffold in [D1](../.worklog/README.md#d1-run-laravel-rust-with-compose-and-laravel-dev).

## Structure and current behavior

- [`js/app.tsx`](js/app.tsx) initializes Inertia and reloads the current page when Laravel sends its development restart event.
- [`views/app.html`](views/app.html) provides the HTML shell and loads the Inertia entry point and current page through Vite. [`css/app.css`](css/app.css) is the Tailwind entry point.
- [`js/pages/Welcome.tsx`](js/pages/Welcome.tsx) requests the same-origin `/api/readyz` endpoint on mount and when the user retries. It shows checking, connected, or unavailable and aborts an outstanding request when the page unmounts. [`js/pages/Error.tsx`](js/pages/Error.tsx) renders the Inertia error status and message from Laravel.

## Working rules

- Keep component filenames aligned with the names passed to `inertia::render`. Update React prop types alongside changes to Rust handlers or shared props. See the [backend contract](../src/README.md#http-contract).
- Use same-origin requests for Laravel endpoints. `APP_URL` is the browser's Laravel origin, and `DEV_ASSET_ORIGIN` is the browser's Vite origin. [`vite.config.ts`](../vite.config.ts) uses them to configure asset URLs, CORS, and hot reload when host ports change.
- Run `docker compose exec app npm run types:check` for TypeScript changes. For changes to the welcome page or asset wiring, also load the page in a browser and verify the connection status and retry behavior. Use the [local run instructions](../README.md#local-development) to start the app.
