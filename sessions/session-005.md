# Break down plan milestone 2

> Read [docs](docs/) plan files.\
> Create a new subdirectory, then split plan step #2 into small implementation tasks, and put each of these tasks into its own file.\
> Mention as much details as you can for each step, directory structure, file names, design patterns, DB schema/queries, APIs, packages used, class names .. etc. anything that will help me to understand the final outcome of this step.\
> Don't make too many steps, and make each of them reviewable, the plan and the generated code. \
> Plan milestone #2 only, don't plan the other steps yet.\
> Don't make any assumptions, always ask for clarifications.

<details><summary>3 previous messages</summary>

> I’ll read the plans and module contracts, then check the existing code so the milestone 2 tasks use the project’s actual file names and interfaces. I’ll ask about choices those sources leave open.
>
> I’ll use the three review boundaries you chose and keep the sample at `/`. I’ll check the installed Laravel Rust code before proposing the database and HTTP contracts, especially where the framework might record a plan URL.
>
> Plan
>
> # Milestone 2 · Start and revisit plans
>
> Add three task files under `docs/02-plan-links/` and link them in review order from [the milestone overview](docs/02-plan-links.md). Each file will identify the code it introduces, the contract the next task can rely on, and how to verify the change independently. The deliverable is the documentation for milestone 2. Application changes described in the files are future implementation work.
>
> ## 1. `01-store-the-opening-conversation.md`
>
> **Review outcome:** A database test can create a plan and its opening learner message together, then retrieve that conversation using its link token.
>
> - Add `database/migrations/2026_12_07_000000_create_plans_and_messages.rs`. The existing `migrations!` declaration in `src/app.rs` discovers the migration. Define `plans` with a bigint primary key, unique non-null `token_digest` containing 64 lowercase hex characters, and a creation timestamp. Define `plan_messages` with a bigint primary key, non-null `plan_id` foreign key to `plans.id`, `role`, `body` as PostgreSQL `text`, and a creation timestamp. Index `(plan_id, id)` for ordered transcript reads. The opening message is the source of the goal text in this milestone.
> - Add `src/plans.rs` and register it in `src/lib.rs`. Keep token generation, digest calculation, and the two persistence operations together. Use `laravel::str::try_random(43)` for an OS-generated alphanumeric token. Declare `sha2` and `hex` as direct Cargo dependencies using versions already present in `Cargo.lock`. Hash the exact, case-sensitive token bytes.
> - Specify the write sequence with bound parameters. In one Laravel database transaction, insert the digest into `plans`, obtain the new ID with `RETURNING id`, then insert `(plan_id, 'learner', opening_message)` into `plan_messages`. Return the token only after commit. For reads, resolve the unique digest, then select `role, body` for the resolved `plan_id` in ascending message-ID order.
> - Include PostgreSQL checks for a successful write, rollback when the message insert fails, and isolation between two plans. Verify that the stored digest matches the issued token’s hash and that the raw token is absent from stored records. Document the migration and queries in the database contract. Record the bearer-link decision under the next available work-log ID at first implementation.
>
> ## 2. `02-create-and-resolve-plan-links.md`
>
> **Review outcome:** The real Laravel HTTP harness can create two independent plans and reopen either conversation without cookies or a browser UI.
>
> - Add `src/http/handlers/plans.rs`, export it from the handlers module, and register two routes in `src/routes/api.rs`. Keep handlers responsible for HTTP validation and response mapping. Reuse the persistence operations from task 1.
> - `POST /api/plans` accepts `{ "openingMessage": "Learn FastAPI" }`. Trim surrounding whitespace, preserve internal whitespace, and reject missing, non-string, empty, or whitespace-only messages with HTTP `422` and an `openingMessage` field error. On success, return HTTP `201` with `{ "planUrl": "/plans/view#<token>" }`.
> - `GET /api/plans/current` reads `Authorization: Bearer <token>` using Laravel’s `Request::bearer_token()`. Return HTTP `200` with `{ "messages": [{ "role": "learner", "body": "Learn FastAPI" }] }`. Use the same generic `404` response for missing, malformed, and unknown tokens. A database failure receives a generic server error so the browser can offer retry. Apply `Cache-Control: no-store` to both endpoints. Keep authorization headers, create-response bodies, and learner text out of logs.
> - Add `tests/plan_links.rs` using `#[laravel::test]`. Assert status, response shape, and stored effects. Create “Learn FastAPI” and “Build a CLI,” reopen each with only its issued token, and verify its exact transcript. Cover invalid input with zero writes, unknown credentials with no conversation data, and repeated reads with unchanged row counts. Update the Rust and test contracts with the verified behavior.
>
> ## 3. `03-start-copy-and-revisit-in-the-browser.md`
>
> **Review outcome:** A learner can start from `/`, create a plan, copy its link, and see the same saved opening message in a fresh browser session.
>
> - Add a **New plan** link to `resources/js/pages/Workspace.tsx`. Register `GET /plans/new` and `GET /plans/view` in `src/routes/web.rs` and pair their Inertia component names with `resources/js/pages/NewPlan.tsx` and `resources/js/pages/SavedPlan.tsx`. Keep the scripted sample at `/` and the setup check at `/setup`.
> - `NewPlan` owns the labeled opening-message field, submission state, and field error. Submit to the task 2 endpoint, disable repeat submission while the request is pending, retain input on failure, and navigate to the returned relative URL on success.
> - `SavedPlan` reads the URL fragment and sends it in the authorization header to the same-origin transcript endpoint. The initial page request is always `GET /plans/view`, which keeps the bearer token out of Laravel’s request path and previous-URL session storage. Handle changes between two plan fragments in the same tab by clearing the previous transcript and canceling or ignoring its outstanding request.
> - Render the saved learner message and a **Learning path** region explaining that a path has yet to be generated. Provide **Copy plan link** with confirmation and a selectable URL if clipboard access fails. Explain that anyone with the link can access the plan. A missing-plan state offers **New plan**. A transient read failure offers **Retry** for the same link.
> - Include a browser walkthrough for blank submission, two goals created in one browser, reload, opening a copied link in a private window, switching between links, an unknown link, and clipboard fallback. Verify the token stays out of request URLs, server logs, and database session payloads. Check the form and copy action with a keyboard and at 375 CSS pixels.
>
> Each task file will name the affected module READMEs and its review commands. The final review will use the repository’s Compose migration workflow, `docker compose exec app cargo test --locked`, and `docker compose exec app npm run types:check`. The walkthrough requires PostgreSQL and the browser app and can run without an LLM provider.
</details>

I found two places where a token in `/plans/{token}` could be recorded. Laravel Rust includes the request path in tracing, and its web middleware remembers the full URL of ordinary GET requests. This project uses PostgreSQL-backed sessions.

I propose a link shaped like `/plans/view#<token>`. On a fresh visit, Laravel serves the Inertia page at `/plans/view`. React reads the fragment and sends the token in an `Authorization: Bearer` header to `GET /api/plans/current`. Rust verifies the digest and returns only that plan’s transcript. The copied link still works in a fresh browser, and the token stays out of the requested URL.

The creation form would send `{ "openingMessage": "Learn FastAPI" }` to `POST /api/plans`. Rust would trim the message, return a field error for blank input, and otherwise insert a plan and its first learner message in one transaction. I propose two tables, `plans` and `plan_messages`, a 43-character alphanumeric token from Laravel’s OS-backed `try_random`, and a unique SHA-256 digest for lookup. The create response would return the link once. The saved page would show the opening message, **Copy plan link**, **New plan**, and the pending-path state.

> Split the plan to files as described earlier.

<details><summary>1 previous message</summary>

> I’ll write the three task files under `docs/02-plan-links/`, link them from the milestone overview, and check the links and technical details against the repository.
</details>

Split [milestone 2](./docs/02-plan-links.md) into three implementation tasks, each with its own review criteria.

1. [Store the opening conversation](./docs/02-plan-links/01-store-the-opening-conversation.md) specifies the PostgreSQL schema, token hashing, SQL queries, and tests for rollback and plan isolation.
2. [Create and resolve plan links](./docs/02-plan-links/02-create-and-resolve-plan-links.md) defines the Rust handlers, JSON requests and responses, validation, and HTTP integration tests.
3. [Start, copy, and revisit in the browser](./docs/02-plan-links/03-start-copy-and-revisit-in-the-browser.md) describes the React pages, clipboard fallback, conversation switching, and private-window acceptance check.

Verified all 23 local documentation links and heading anchors. The changes are documentation only.

> Implement this plan, step by step, and stop after each step for me to review and approve.

<details><summary>3 previous messages</summary>

> I’ll implement task 1, verify it against PostgreSQL, and stop for your review before adding any HTTP routes or browser code.
>
> I found one correction to the plan. Laravel Rust 0.2.0 keeps `try_random` inside an internal crate. I’ll use the already-locked `rand` package to generate the same 43-character tokens and return an error if OS randomness is unavailable.
>
> The migration applied, and all three storage tests passed against PostgreSQL. The rollback test forced the message insert to fail and confirmed that the existing plan survived and the attempted new plan left no row. I’ll update the module contracts and run the full Rust suite before handing this step over.
</details>

**Step 1 is ready for review.** PostgreSQL now saves a plan and its opening learner message in one transaction. The caller receives a 43-character bearer token after commit. The database stores its SHA-256 digest and uses it to retrieve that plan’s messages in order. [Storage implementation](./src/plans.rs) · [Migration](./database/migrations/2026_12_07_000000_create_plans_and_messages.rs)

The migration ran in Compose, formatting passed, and **all six Rust tests passed**. The three new tests cover digest lookup, transcript ordering and isolation, invalid or unknown tokens, and rollback when the opening message cannot be stored. [Storage tests](./tests/plan_storage.rs)

One detail changed from the plan. Laravel Rust 0.2.0 keeps its fallible random-string helper internal, so token generation uses the already-locked `rand` crate with OS randomness.

The changes are uncommitted. The applicable commit trailer is `Decision: D4`. I’ll wait for your approval before starting step 2.

> Approved, move to the next step

<details><summary>2 previous messages</summary>

> I’ll implement step 2, test the create and read endpoints against PostgreSQL, and stop for your review before starting the browser pages.
>
> All five endpoint tests passed. They verified that each token opens only its own transcript, invalid goals write nothing, and both successful and failed responses carry `Cache-Control: no-store`. I’ll update the route and test contracts and run the full Rust suite.
</details>

**Step 2 is ready for review.** `POST /api/plans` validates an opening message, saves it, and returns a unique plan link. `GET /api/plans/current` uses the bearer token to return that plan’s transcript without a login or session. Both endpoints send `Cache-Control: no-store`. [Plan handlers](./src/http/handlers/plans.rs) · [HTTP contract](./src/README.md#http-contract)

All **11 Rust tests passed** against PostgreSQL in Compose. Five new tests cover independent conversations, repeated reads, invalid input, missing credentials, cache headers, and storage failures. Formatting passed. [Integration tests](./tests/plan_links.rs)

The changes are uncommitted. The applicable trailer is `Decision: D4`. I’ll wait for your approval before starting step 3, which adds the browser pages for creating, copying, and reopening plans.

> Approved, move to the next step

<details><summary>5 previous messages</summary>

> I’ll implement the two browser pages, then verify the full flow in Compose, including opening a copied link in a fresh browser session.
>
> <details><summary>Created 2 files, edited 4 files, ran 15 commands</summary>
>
> - Ran `cat docs/02-plan-links/03-start-copy-and-revisit-in-the-browser.md resources/README.md resources/js/workspace/README.md`
> - Ran `cat resources/js/pages/{Welcome,Workspace}.tsx src/routes/web.rs src/http/handlers/{plans,workspace}.rs && cat resources/js/app.tsx resources/views/app.html tests/plan_links.rs`
> - Ran `cat README.md | sed -n '42,99p'; tail -15 .worklog/README.md; cat package.json; ls -a /tmp | rg 'chrome|playwright|browser|plan|check' | head -80`
> - Ran `cat src/README.md tests/README.md && git status --short && command -v chromium; command -v google-chrome; command -v playwright; command -v node; ls -d [temporary path redacted] ~/.cache/ms-playwright/* node_modules ~/.npm/_npx/*/node_modules/playwright* /usr/bin/*chrom* 2>/dev/null; cat tsconfig.json; cat compose.yaml`
> - Ran `ls /opt /usr/local/lib/node_modules; python3 -c "import importlib.util;print({p:bool(importlib.util.find_spec(p)) for p in ['playwright','selenium','websocket','websockets']})"; ls '/mnt/c/Program Files/Google/Chrome/Application/chrome.exe' '/mnt/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe' 2>/dev/null; ls /usr/lib | rg 'chrom|firefox|webkit'; ls ~/.cache; cat resources/css/app.css`
> - Ran `rg --files --hidden /tmp /opt /usr/local/lib [local path redacted] -g '!*.log' -g 'headless_shell' -g 'chrome-headless-shell' -g 'chrome' -g 'package.json' | rg 'chrome(-headless-shell)?$|headless_shell$|/(playwright|puppeteer)(-core)?/package.json' | head -30; docker compose ps --format '{{.Service}} {{.Status}} {{.Ports}}'`
> - Ran `docker compose ps --format '{{.Service}} {{.Status}} {{.Ports}}'`
> - Wrote `./resources/js/pages/NewPlan.tsx` (+65 -0)
> - Wrote `./resources/js/pages/Workspace.tsx` (+6 -1)
> - Wrote `./src/http/handlers/plans.rs` (+9 -0)
> - Wrote `./src/routes/web.rs` (+3 -1)
> - Wrote `./tests/plan_links.rs` (+12 -0)
> - Wrote `./resources/js/pages/SavedPlan.tsx` (+131 -0)
> - Ran `rg --files --hidden --no-ignore [local path redacted] ~/.npm /usr/local/lib/node_modules [local path redacted] -g 'package.json' -g '!**/.git/**' 2>/dev/null | rg '/(playwright-core|puppeteer-core)/package.json' | head -15; node -p 'process.version + " " + typeof WebSocket'; ldd ~/.cache/puppeteer/chrome-headless-shell/*/*/chrome-headless-shell | rg 'not found'; rg -n 'fn encode|fn decode\(' ~/.cargo/registry/src/*/laravel-rust-http-0.2.0/src/session/{middleware.rs,store*} | head -30`
> - Ran `docker compose exec -T app npm run types:check`
> - Ran `docker compose exec -T app cargo test --locked`
> - Ran `npm cache ls puppeteer-core | head -20; npm cache ls playwright | head -20; ls /usr/share/nodejs | rg '^(ws|puppeteer|playwright|undici)$'; rg --files --hidden --no-ignore /opt /tmp /usr/share/nodejs [local path redacted] -g 'package.json' 2>/dev/null | rg '/(puppeteer-core|playwright-core|ws)/package.json' | head -20; sed -n '257,304p' ~/.cargo/registry/src/*/laravel-rust-http-0.2.0/src/session/middleware.rs; rg -n 'payload|STANDARD' ~/.cargo/registry/src/*/laravel-rust-http-0.2.0/src/session/store/database.rs | head -30`
> - Ran `mktemp -d [temporary path redacted] && npm cache ls playwright-core | head -10; rg -n 'STANDARD\.(encode|decode)\(' ~/.cargo/registry/src/*/laravel-rust-{database,http,}0.2.0/src -g '*session*.rs' | head -30; cat .env.example | rg 'SESSION_'`
> - Ran `npm install --offline --prefix [temporary path redacted] --no-audit --no-fund --ignore-scripts playwright-core@1.65.1 && rg -n 'STANDARD\.(encode|decode)|payload' ~/.cargo/registry/src/*/laravel-rust-0.2.0/src/session* ~/.cargo/registry/src/*/laravel-rust-http-0.2.0/src/session/store* | head -45`
> - Ran `npm install --prefix [temporary path redacted] --no-audit --no-fund --ignore-scripts playwright-core@1.65.1`
> - Ran `rg -n 'STANDARD\.(encode|decode)|payload' ~/.cargo/registry/src/*/laravel-rust-0.2.0/src/session* ~/.cargo/registry/src/*/laravel-rust-http-0.2.0/src/session/store* | head -65; rg -n 'session\.id|last_activity' ~/.cargo/registry/src/*/laravel-rust-0.2.0/src | rg 'database|session' | head -36; cat tests/workspace.rs; ls [temporary path redacted]`
>
> </details>
>
> Both page routes pass their Rust tests, and TypeScript passes. I’ll now exercise the clipboard, fragment switching, retry, and private-window behavior in Chromium against the running app.
>
> <details><summary>Ran 4 commands</summary>
>
> - Ran `ls /usr/local/n/versions/node /opt/node* 2>/dev/null; cat [temporary path redacted] | head -22; cat resources/js/workspace/SampleChat.tsx | head -62; rg -n 'previous_url\(' ~/.cargo/registry/src/*/laravel-rust-http-0.2.0/src/session/mod.rs -A8`
> - Ran `cat > [temporary path redacted] <<'JS'
> const {chromium} = require('playwright-core');
> const assert = require('node:assert/strict');
> const {execFileSync} = require('node:child_process');
> const {randomUUID} = require('node:crypto');
> const fs = require('node:fs');
> const root = process.env.HOME + '/.cache/puppeteer/chrome-headless-shell/';
> const version = fs.readdirSync(root).find(name => name.startsWith('linux-'));
> const executablePath = root + version + '/chrome-headless-shell-linux64/chrome-headless-shell';
> const origin = 'http://127.0.0.1:8000';
> const started = new Date().toISOString();
> const agent = 'PlanBrowserCheck-' + randomUUID();
> const requestUrls = [];
> const pageErrors = [];
> let stage = 'launch', browser;
> async function milestone(name, fn) { stage = name; await fn(); console.log('PASS',name); }
> async function context(extra = {}) {
>   const c = await browser.newContext({userAgent:agent, ...extra});
>   c.on('request', r => requestUrls.push(r.url()));
>   c.on('page', p => p.on('pageerror', e => pageErrors.push(e.name)));
>   return c;
> }
> async function text(p, s) { await p.getByText(s,{exact:true}).waitFor(); }
> async function goal(p, s) { await text(p,s); assert.equal(await p.locator('ol li').count(),1); }
> async function main() {
>   browser = await chromium.launch({executablePath,headless:true});
>   const c = await context();
>   await c.grantPermissions(['clipboard-read','clipboard-write'],{origin});
>   const p = await c.newPage();
>   p.setDefaultTimeout(7000);
>   let first, second, privatePage;
>   await milestone('sample and setup',async()=>{
>     await p.goto(origin+'/setup'); await text(p,'Connected');
>     await p.goto(origin); await p.getByRole('button',{name:'Try the FastAPI book API goal'}).click();
>     await text(p,'Assistant'); await p.getByRole('link',{name:'New plan'}).click();
>   });
>   await milestone('blank validation and failed create retain input',async()=>{
>     const field = p.getByRole('textbox'), send = p.getByRole('button',{name:'Start plan'});
>     await field.fill('   '); await send.click(); await text(p,'Enter a goal to start your plan.');
>     assert.equal(await field.getAttribute('aria-invalid'),'true');
>     await field.fill('Learn FastAPI'); await p.route('**/api/plans',r=>r.abort(),{times:1});
>     await send.click(); await text(p,'Couldn’t save your plan. Try again.');
>     assert.equal(await field.inputValue(),'Learn FastAPI');
>   });
>   await milestone('create, copy, and reload',async()=>{
>     await p.getByRole('button',{name:'Start plan'}).click(); await goal(p,'Learn FastAPI');
>     await text(p,'Your learning path hasn’t been generated yet.');
>     await p.getByRole('button',{name:'Copy plan link'}).click(); await text(p,'Plan link copied.');
>     first = await p.evaluate(()=>navigator.clipboard.readText());
>     assert(first === p.url() && /^#\w{43}$/.test(new URL(first).hash));
>     await p.reload(); await goal(p,'Learn FastAPI');
>   });
>   await milestone('phone-width keyboard creation and independent second goal',async()=>{
>     await p.setViewportSize({width:375,height:800}); await p.getByRole('link',{name:'New plan'}).focus();
>     await p.keyboard.press('Enter'); await p.getByRole('textbox').waitFor();
>     await p.keyboard.press('Tab'); assert(await p.getByRole('textbox').evaluate(e=>e===document.activeElement));
>     await p.keyboard.type('Build a CLI'); await p.keyboard.press('Tab'); await p.keyboard.press('Enter');
>     await goal(p,'Build a CLI'); second=p.url(); assert(second!==first);
>     assert(await p.evaluate(()=>document.documentElement.scrollWidth<=window.innerWidth));
>   });
>   await milestone('fresh private context, clipboard fallback, keyboard selection',async()=>{
>     const privateC = await context({viewport:{width:375,height:800}});
>     await privateC.addInitScript(()=>Object.defineProperty(navigator,'clipboard',{value:{
>       writeText:async()=>{throw new DOMException('Denied','NotAllowedError')}
>     }}));
>     privatePage = await privateC.newPage(); privatePage.setDefaultTimeout(7000);
>     await privatePage.goto(first); await goal(privatePage,'Learn FastAPI');
>     const copy=privatePage.getByRole('button',{name:'Copy plan link'});
>     await copy.focus(); await privatePage.keyboard.press('Enter');
>     const manual=privatePage.getByRole('textbox',{name:'Select and copy your plan link'});
>     await manual.waitFor(); await privatePage.keyboard.press('Tab');
>     assert(await manual.evaluate(e=>e===document.activeElement&&e.selectionEnd-e.selectionStart===e.value.length));
>     assert((await manual.inputValue())===first);
>   });
>   await milestone('fragment switch, back, stale response suppression',async()=>{
>     const q=privatePage;
>     await q.evaluate(hash=>location.hash=hash,new URL(second).hash);
>     await goal(q,'Build a CLI'); assert.equal(await q.getByRole('textbox').count(),0);
>     await q.goBack(); await goal(q,'Learn FastAPI');
>     let release, entered;
>     const hold=new Promise(r=>release=r), waiting=new Promise(r=>entered=r);
>     await q.route('**/api/plans/current',async route=>{
>       const res=await route.fetch(); entered(); await hold;
>       try { await route.fulfill({response:res}); } catch {}
>     },{times:1});
>     await q.evaluate(hash=>location.hash=hash,new URL(second).hash); await waiting;
>     await text(q,'Loading conversation…'); assert.equal(await q.locator('ol li').count(),0);
>     await q.evaluate(hash=>location.hash=hash,new URL(first).hash);
>     await goal(q,'Learn FastAPI'); release(); await q.waitForTimeout(150); await goal(q,'Learn FastAPI');
>   });
>   await milestone('missing links and read retry',async()=>{
>     await p.goto(origin+'/plans/view'); await text(p,'Plan not found');
>     await p.evaluate(()=>location.hash='x'.repeat(43)); await text(p,'Plan not found');
>     await p.route('**/api/plans/current',r=>r.abort(),{times:1}); await p.goto(second);
>     await text(p,'Couldn’t load this conversation.'); await p.getByRole('button',{name:'Retry'}).click();
>     await goal(p,'Build a CLI');
>   });
>   await milestone('request URL, application log, and decoded session checks',async()=>{
>     const tokens=[first,second].map(s=>new URL(s).hash.slice(1));
>     assert(requestUrls.some(u=>new URL(u).pathname==='/api/plans/current'));
>     assert(requestUrls.every(u=>tokens.every(t=>!u.includes(t))));
>     const logs=execFileSync('docker',['compose','logs','--no-color','--since',started,'app'],{encoding:'utf8'});
>     assert(logs.includes('/plans/view')); assert(tokens.every(t=>!logs.includes(t)));
>     const sql="SELECT payload FROM sessions WHERE user_agent = '"+agent+"'";
>     const rows=execFileSync('docker',['compose','exec','-T','db','sh','-c','exec psql -XAt -v ON_ERROR_STOP=1 -U "$POSTGRES_USER" -d "$POSTGRES_DB"'],{input:sql,encoding:'utf8'});
>     const sessions=rows.trim().split('\n').map(row=>JSON.parse(row));
>     assert(sessions.length>=2 && sessions.some(s=>JSON.stringify(s).includes('/plans/view')));
>     assert(tokens.every(t=>!JSON.stringify(sessions).includes(t))); assert.equal(pageErrors.length,0);
>   });
> }
> main().catch(e=>{console.error('FAIL', stage, String(e.message).replace(/[A-Za-z0-9]{40,}/g,'[redacted]').slice(0,800));process.exitCode=1;}).finally(async()=>{if(browser) await browser.close()});
> JS`
> - Ran `node [temporary path redacted]`
> - Ran `python3 - <<'PY'
> from pathlib import Path
> p=Path('[temporary path redacted])
> s=p.read_text().replace("await text(p,s); assert.equal(await p.locator('ol li').count(),1);","await p.locator('ol li').getByText(s,{exact:true}).waitFor(); assert.equal(await p.locator('ol li').count(),1);")
> p.write_text(s)
> PY`
>
> </details>
</details>



<details><summary>2 previous messages</summary>

> Steps 1 and 2 are complete. Step 3 is implemented, and all 12 Rust tests and the TypeScript check pass. I’m finishing the browser walkthrough. Its first run checked for the saved message before navigation had finished, so I’ve corrected that check and will rerun it.
>
> <details><summary>Edited 5 files, ran a command</summary>
>
> - Ran `node [temporary path redacted]`
> - Wrote `./.worklog/README.md` (+2 -2)
> - Wrote `./README.md` (+2 -0)
> - Wrote `./resources/README.md` (+4 -0)
> - Wrote `./src/README.md` (+3 -1)
> - Wrote `./tests/README.md` (+1 -0)
>
> </details>
</details>

All **12 Rust tests** and the TypeScript check passed. Chromium also verified clipboard fallback, keyboard use at phone width, switching between plans during a delayed read, and retry after a failed read. The test tokens were absent from request URLs, application logs, and decoded sessions.

The changes are uncommitted and await your approval. The applicable commit trailer is `Decision: D4`.
