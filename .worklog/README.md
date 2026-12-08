# Work log

Keep this log under 200 lines. Record material decisions alongside their first implementation, using the next sequential ID. Add a `Decision: D<n>` trailer for each applicable decision and record the commit's short hash here. Preserve Git history and keep personal details out of the log. Before submission, verify with `git log --grep="Decision: D1" --oneline` and `git log --oneline -- .worklog/README.md`.

## About your build

Browser UI built with Laravel Rust, React with Inertia, PostgreSQL, and Docker Compose. Coding agent is Codex (GPT-6). The agent feature uses OpenAI GPT-6.2 Sol (`gpt-6.2-sol`) through the Responses API.

### D1. Run Laravel Rust with Compose and `laravel dev`

- **When:** Day 1
- **Area:** Stack and local development
- **Context:** The hackathon assigns Rust, and the demo needs a local browser UI with a simple development workflow.
- **Options considered:** Standalone Axum with a separate React SPA or Laravel Rust with Inertia. For startup, we considered a compiled runtime, `laravel dev` with automated initialization, and `laravel dev` with manual setup.
- **Choice:** Pin Laravel Rust and its React scaffold. Run the app and PostgreSQL in Compose, copy `.env.example` to a local `.env`, apply migrations explicitly, and start the app with `laravel dev`.
- **Why:** Inertia and Laravel's conventions simplify the UI setup, and `laravel dev` provides hot reload. Manual initialization adds a few first-run commands and keeps the Compose setup small.
- **Agent's role:** The agent first proposed Axum. The participant identified Laravel Rust, accepted the beta, chose `laravel dev`, and directed the switch from automated initialization to a manually maintained `.env` and explicit migrations.
- **Commits:** `647cc75`. **Looking back:** The first image download dominated setup time on WSL. Compose readiness and a browser check verified Laravel, Vite, and PostgreSQL together.

### D2. Open the scripted sample at the home route

- **When:** Day 2 **Area:** Workspace entry and sample interaction **Context:** The first learner-facing feature needs an entry point while the existing database check is still useful during setup.
- **Options considered:** Keep the connection check at `/` and link to `/sample`, put both on the home page, or move the check to `/setup`. **Choice:** Serve the sample at `/` and the connection check at `/setup`. A goal button reveals one fixed conversation in React state. **Why:** Learners open directly into the workspace. The synthetic conversation can be reviewed repeatedly without a provider or a saved plan, and developers retain a dedicated readiness screen.
- **Agent's role:** The agent outlined the route and interaction options. The participant chose the two routes and requested that selecting the goal reveal the example. **Commits:** Implemented in `4eadcc8`. Its message includes `Decision: D2` directly below the subject, in the same paragraph. Git reports an empty trailer block. **Looking back:** D16 replaced the sample with saved goals.

### D3. Count practiced and already-known exercises separately

- **When:** Day 2 **Area:** Learning path and progress **Context:** The sample needs to tell learners what remains and which exercise is available next.
- **Options considered:** Treat skipping as deferring the exercise, or record that the learner already knows its specific outcome. **Choice:** Count completed, already known, and remaining separately. Both completed and already known satisfy prerequisites. Derive the first eligible exercise from the ordered list and these statuses. **Why:** A learner can move past familiar material while the completed count still measures exercises practiced. Blocked exercises count toward the remaining work.
- **Agent's role:** The participant clarified the meaning of skipping during planning. The agent implemented the summary and guarded task updates in two reviewable steps. **Commits:** Implemented in `4eadcc8`. The same message includes `Decision: D3` in the subject paragraph. **Looking back:** In the browser walkthrough, marking A already known unlocked B. Completing B and C finished the sample with two completed and one already known. Reset kept the exchange visible.

### D4. Resolve plan links by token digest

- **When:** Day 3
- **Area:** Conversation storage and revisit links
- **Context:** A learner needs independent goals that reopen in another browser. Anyone with a link can access its plan.
- **Options considered:** Account or session ownership, a bearer token in the URL path, or a token in the URL fragment sent to a fixed API endpoint.
- **Choice:** Store a unique SHA-256 digest and create the plan and opening learner message atomically. The browser link carries the raw token in the fragment and uses a bearer header for lookup.
- **Why:** A copied link works across browsers. Keeping its token in the fragment keeps it out of traced request paths and web-session URL history at the cost of a separate transcript request.
- **Agent's role:** The participant requested one link per conversation and approved the fragment design. The agent implemented storage and used the locked `rand` crate because Laravel Rust 0.2.0 exposes its fallible random-string helper only internally.
- **Commits:** `9ed0458`.
- **Looking back:** PostgreSQL and HTTP tests verified atomic creation and isolated reads. Chromium reopened a copied link in a fresh session, switched conversations during a delayed read, and recovered from a failed lookup. Issued tokens were absent from request URLs, app logs, and decoded sessions for the walkthrough.

### D5. Store one confirmed profile per plan

- **When:** Day 3
- **Area:** Skill profile storage, API, and manual confirmation
- **Context:** A learner needs to confirm a free-form goal and skills, then reopen or edit them through the existing plan link.
- **Options considered:** Extend the current plan read or add a dedicated profile read. Start with the opening message or an empty goal. Recognize exact catalog names or link only explicitly selected suggestions.
- **Choice:** Plan one PostgreSQL profile per saved plan with ordered skills. Extend the current plan read and use a version-checked profile save. Prefill the goal, keep blank experience unknown, require explicit confirmation for zero skills, and recognize unique exact catalog names case-insensitively.
- **Why:** A single read restores the conversation and its confirmed profile. Version checks protect a newer edit. The form records the learner's own wording and gives known skills stable catalog IDs.
- **Agent's role:** The agent offered alternatives. The participant selected the combined read, form defaults, and catalog matching rules and approved the three-task split.
- **Commits:** `09116e9`.
- **Looking back:** PostgreSQL tests verified atomic writes and stale-version rejection. Chromium confirmed keyboard catalog selection, private-link review, draft recovery after failed saves, and isolation when switching plan links.

### D6. Confirm chat intake before handing off to planning

- **When:** Day 3
- **Area:** Agent responsibilities and profile confirmation
- **Context:** The learner needs a live conversation that turns a free-form goal into an editable profile and can resume through a plan link.
- **Options considered:** Use one model workflow or separate intake and planning prompts behind a shared client. Ask about significant omissions or suggest levels upfront.
- **Choice:** Use a dedicated OpenAI Responses client with strict output schemas. Intake asks focused questions or proposes an editable draft. On explicit opt-out, preserve unknowns and label suggested levels. Future planning starts from the confirmed profile.
- **Why:** Confirmation lets learners correct model output before it affects the path, including when they choose to proceed with incomplete information.
- **Agent's role:** The participant selected OpenAI and `gpt-6.2-sol`, requested a separate client, proposed distinct intake and planning roles, and approved explicit opt-out and draft review.
- **Commits:** `9c379fa`.
- **Looking back:** Chromium verified two live GPT-6.2 Sol conversations. The FastAPI draft preserved the learner’s stated experience and levels. The Gleam draft preserved unknowns after an explicit opt-out and reopened in a private window. Fixed replies also verified labeled suggested levels.

### D7. Save intake turns before calling the provider

- **When:** Day 3
- **Area:** Conversation storage and recovery
- **Context:** The bearer link, learner message, and manual profile entry need to survive a failed or interrupted provider call.
- **Options considered:** Send the opening turn automatically or require a second click. Hold the database lock during the call or claim the turn before releasing the lock. Keep a draft in the browser or save it so the link can restore it.
- **Choice:** Save the conversation first and start chat automatically on the saved page. PostgreSQL stores the transcript and validated draft. An expiring claim identifies the active attempt. Retry uses the same saved learner message.
- **Why:** Calls can fail or outlast a browser visit. A short database transaction establishes which attempt may publish a reply while another tab can still open the plan or confirm a profile.
- **Agent's role:** The participant requested automatic start and approved reopening saved drafts. The agent implemented the claim, retry, and manual fallback.
- **Commits:** `9c379fa`.
- **Looking back:** PostgreSQL tests verified retry without duplicate messages, expired-claim recovery, and draft persistence. Chromium verified manual confirmation during a no-key failure and draft reopening with a fixed reply.

### D8. Drive gap analysis from learner chat

- **When:** Day 3
- **Area:** Gap analysis, chat, and profile updates
- **Context:** A learner needs to understand what they still need to learn for a confirmed goal and correct the evidence as they go.
- **Options considered:** Use an explicit analyze button or respond to learner chat. Start a call on opening an older plan or wait for the next learner message. Handle missing details in a separate panel or in the conversation.
- **Choice:** Start evaluation from the next learner message. Chat can explain the analysis, ask a focused question, run or rerun the evaluation, and apply explicit profile corrections. A request to proceed with missing information permits a conservative analysis.
- **Why:** The learner can ask about the reasoning and refine it in the same conversation. Opening a saved link restores the previous result without starting a model call.
- **Agent's role:** The participant chose automatic evaluation within chat, asked to wait for a learner message, and directed chat to handle questions, updates, and reruns.
- **Commits:** `797f19e`.
- **Looking back:** Chromium verified that opening a confirmed plan does not call the model. Live FastAPI chat answered a follow-up and applied a Python-level correction before rerunning.

### D9. Verify gap evidence and bind results to profile versions

- **When:** Day 3
- **Area:** Skill matching and analysis persistence
- **Context:** The next milestone needs reliable gap IDs and evidence, including for goals outside the starter catalog.
- **Options considered:** Store model-generated status and identifiers or derive them in Rust from a validated proposal. Replace the current result as soon as a refresh starts or keep it until the next result is valid.
- **Choice:** Use catalog IDs and stable plan-local keys for custom skills. Check evidence against the profile, derive status from confirmed levels and verified transfer references, and save the latest valid analysis with its source profile version.
- **Why:** Skill taxonomy links describe relationships. Verified evidence supports transfer, and a matching confirmed level can establish proficiency. Version checks protect concurrent edits and preserve the last analysis when a refresh fails.
- **Agent's role:** The agent designed the validation and persistence around the participant’s free-form goals and chat-driven workflow.
- **Commits:** `797f19e`.
- **Looking back:** Live FastAPI chat credited REST and kept FastAPI practice after the Python correction. Live Gleam chat gave SQL no unrelated credit. Fixed responses verified duplicate handling, a covered goal, and preserving the prior result after an invalid refresh.

### D10. Make OpenAI response logging opt-in for local debugging

- **When:** Day 3
- **Area:** Provider diagnostics and privacy
- **Context:** Intake used one warning for parsing, incomplete responses, refusals, and validation failures. It gave too little detail to diagnose intermittent failures.
- **Options considered:** Log only more specific rejection reasons or also offer response-body logging for local debugging.
- **Choice:** Log specific rejection reasons by default. Allow an explicit local flag to show response bodies in the server console with credential redaction.
- **Why:** The console body helps inspect a failed proposal and can contain conversation details. Keeping it opt-in limits that exposure.
- **Agent's role:** The participant reported the generic error and requested raw response logging. The agent added targeted reasons and a local toggle.
- **Commits:** `797f19e`.
- **Looking back:** Two live synthetic replies produced console events. The configured API key was absent from the logs, and a unit test verified credential redaction.

### D11. Generate the first path automatically and retain saved exercises

- **When:** Day 3 **Area:** Learning-path lifecycle **Context:** A saved gap analysis needs an exercise path. Later analysis may change while the learner still relies on the exercises already saved.
- **Options considered:** Generate from the first saved analysis or wait for another chat request. Replace an existing path on reevaluation or retain it for the later revision flow.
- **Choice:** Generate automatically from a current saved analysis. Finish a covered goal with an empty path and no model call. Preserve a saved path and flag it when the analysis or profile changes. **Why:** The learner gets exercises without another action. Separately saving the analysis keeps it available when generation fails. A later analysis cannot silently replace saved work.
- **Agent's role:** The participant chose automatic generation and asked to keep the saved path visible.
- **Commits:** `805c427`. **Looking back:** Live FastAPI chat created the first path automatically. Correcting Python experience updated the gaps and kept the exercises visible with their original IDs and an older-analysis notice.
### D12. Validate dependencies and assign task identities on the server

- **When:** Day 3 **Area:** Path validation and persistence **Context:** Model proposals may arrive out of order, have invalid prerequisites, or omit a gap. Later progress needs a durable task identity.
- **Options considered:** Persist the model's order and IDs or validate and order tasks in Rust before assigning database IDs. Save separate tasks and prerequisites or store one encoded result.
- **Choice:** Check full gap coverage, positive estimates, and an acyclic dependency graph. Save ordered task rows and prerequisite references together, using database-generated task IDs and the source analysis revision. **Why:** Reloading restores a complete, ordered path. The task IDs and prerequisites are available for server-side progress checks in the next milestone.
- **Agent's role:** The agent designed validation and storage for the agreed generation behavior.
- **Commits:** `805c427`. **Looking back:** Fixed replies verified coverage and dependency rejection, ordered saves, and recovery after an expired attempt. Live FastAPI and Gleam paths had observable outcomes, and reopening the FastAPI link preserved the order and next exercise.
### D13. Record final outcomes only on the current path

- **When:** Day 3 **Area:** Task progress and path eligibility **Context:** Learners need to resume practice with separate counts for completed and already-known exercises. A newer profile or analysis can supersede a path.
- **Options considered:** Allow outcome changes or keep the first recorded outcome. Leave superseded exercises actionable or show their progress in read-only mode.
- **Choice:** Keep the first outcome for an eligible task. Either outcome satisfies prerequisites. Make superseded paths read-only and preserve their outcomes for the later revision flow. **Why:** A repeated request cannot double-count progress or change the recorded outcome. Learners can see what they already completed while working only from the latest path.
- **Agent's role:** The participant chose final outcomes and read-only superseded paths. They directed that completed work carry into the future revision flow.
- **Commits:** `326c48b`, `88d0392` (progress bar). **Looking back:** PostgreSQL tests checked replays, blocked and cross-plan writes, and read-only paths. Chromium verified both outcomes, private-window resume, completion, and preserving progress after a profile edit.
### D14. Preview exercise revisions after saving updated analysis

- **When:** Day 4
- **Area:** Path revisions and progress history
- **Context:** A learner can change goals, correct the profile, or change the pace after starting exercises.
- **Options considered:** Preview the analysis and exercises together or save the analysis immediately. Count obsolete completions in the new path or show them separately.
- **Choice:** Save analysis immediately and require acceptance for exercise revisions. Reuse unchanged outcomes and preserve their progress. List retired completed exercises separately and archive the old path read-only.
- **Why:** Learners can see the latest gap analysis while deciding how to adapt. Progress counts reflect the revised goal and earlier work remains visible.
- **Agent's role:** The participant chose immediate analysis and a separate carry-forward section. The agent designed the preview, version checks, and atomic acceptance.
- **Commits:** `9d9dbb4`. **Looking back:** Live Chromium checks split a 30-minute exercise into shorter work, kept earned progress, and restored the revised path. A live goal change saved analysis first and carried the retired completion separately. Fixed replies verified decline and rejected a preview after progress changed.
### D15. Recover from a real OpenAI authentication failure

- **When:** Day 4 **Area:** Provider recovery and demo **Context:** The demo needs to show how a real provider error affects an existing path.
- **Options considered:** Simulate a failure locally or change the local key and reproduce an actual OpenAI rejection.
- **Choice:** Rehearse with an invalid key using the normal provider adapter. Offer a saved-request retry. Allow enough time on the chat route for two bounded provider calls. **Why:** The same error path serves the demo and real provider failures. Learners can continue exercising on a current path while chat is unavailable.
- **Agent's role:** The participant rejected the initial simulation switch and directed the real invalid-key flow. The agent removed the switch and verified recovery.
- **Commits:** `41c5006`. **Looking back:** Fixed replies exercised timeouts and malformed responses. Chromium verified a live analysis and path, recovery from a real OpenAI HTTP 401, and a successful retry that preserved progress recorded during the failure.
### D16. List saved goals in the learner's browser

- **When:** Day 4 **Area:** Homepage and plan access **Context:** Learners need to reopen their previous plans from the homepage.
- **Options considered:** Keep a browser history of opened links or add account ownership with a server-side index.
- **Choice:** Replace the demo with browser-local goal history. Remember links on creation and successful opens. **Why:** The server stores only link digests. Browser history retains the learner's links without exposing other learners' plans.
- **Agent's role:** The participant requested the goal list and removal of the scripted demo. The agent reused the plan-link flow.
- **Commits:** `3ffb826`. **Looking back:** Chromium verified creation, renaming, and restoring persisted exercise progress from the homepage.
### D17. Give saved goals a progress dashboard and share the app theme

- **When:** Day 4 **Area:** Dashboard, plan reads, and design system **Context:** The participant asked for a friendlier homepage with creation dates and exercise progress, plus consistent application styling.
- **Options considered:** Fetch entire conversation snapshots or serve a compact bearer-scoped goal summary. Use page-specific utility colors or share semantic theme tokens and component styles.
- **Choice:** Load a summary for each remembered plan and apply a shared palette, type scale, and control styles across pages. **Why:** The summary reuses saved path progress without sending transcripts or consulting the model. Shared styles keep the dashboard and plan workflow visually consistent.
- **Agent's role:** The agent designed the dashboard and integrated goal metadata from PostgreSQL and the learning path.
- **Commits:** `3ffb826`. **Looking back:** Chromium verified saved totals, keyboard resume, and summary retry. Rust coverage verifies the creation timestamp and saved progress fields.
### D18. Keep coaching beside the active learning path

- **When:** Day 4 **Area:** Saved plan UX **Context:** The participant asked to prioritize the active plan, keep chat visible while reviewing exercises, and show assistant progress during a reply.
- **Options considered:** Keep one page-wide transcript or give chat its own scroll area. Add server streaming or reveal new replies from the saved response in the browser.
- **Choice:** Use a sticky desktop chat rail and a mobile conversation shortcut. Show new learner messages immediately and progressively reveal new assistant replies from saved snapshots. **Why:** Learners can follow the active path while chatting, and reopening a plan restores the full saved conversation.
- **Agent's role:** The agent designed the layout, scroll behavior, and reply presentation around the participant's direction. **Commits:** `88d0392`.
- **Looking back:** Chromium verified desktop and mobile layout, intake and coaching, retry, reduced motion, and plan switching with fixed API responses. TypeScript and the production build passed.
### D19. Let the coaching agent invoke learning-path tools

- **When:** Day 4 **Area:** Agent orchestration and path persistence
- **Context:** The participant wants one chatbot to collect profile facts and automatically save a profile and path when enough is known. Corrections and path changes should apply during the same turn.
- **Options considered:** Keep confirmation and revision previews or commit automatically. Extend the Responses adapter with a custom loop, use async-openai and write the loop, or embed a Rust agent runner. Considered one shared tool and separate create and update tools.
- **Choice:** Plan one chat orchestrator with typed tools that create or update the profile, analysis, and exercises together. Remove superseded frontend and backend flows. Use Rig for Responses tool dispatch and structured planning. See the [implementation plan](../docs/README.md).
- **Why:** Automatic commits remove approval friction. Existing validation, version checks, and transaction rules keep the saved plan and progress consistent.
- **Agent's role:** The participant specified DB-writing tools, then directed automatic generation and updates without confirmation or compatibility behavior. The participant selected Rig. The agent implemented a single turn claim and a transactionally saved tool result for retry. **Commits:** `9b5e5e2`. **Looking back:** The Rust suite verified tool recovery and progress. Live Chromium verified automatic creation, a combined profile and pace update, and progress restored at mobile width. An invalid live key produced a retryable turn. Field-level diagnostics helped isolate a contradictory initial profile, so listed skills now determine whether the profile has skills.
### D20. Make exercises the source of path instructions

- **When:** Day 4 **Area:** Exercise content and progress
- **Context:** Long exercise headings and separate completion criteria made cards harder to scan. Chat repeated details already shown in the path.
- **Options considered:** Keep a separate finish condition and already-known outcome, or give each exercise complete instructions and one completion action. Keep a chat recap or acknowledge saves briefly.
- **Choice:** Save a short title and detailed description. Use one completion action and show prerequisite details only on blocked exercises. The coach briefly acknowledges successful generation and updates.
- **Why:** The path already displays exercise details and progress. A single completion state simplifies the API and dependency behavior.
- **Agent's role:** The participant directed all three changes. The agent updated the prompts, schema, API, and exercise cards. **Commits:** `9b5e5e2`. **Looking back:** Rust tests verified completion and blocked tasks. Live Chromium verified short acknowledgments, detailed exercise cards, and a pace update that retained completed work.

### D21. Read all saved plans from PostgreSQL

- **When:** Day 4 **Area:** Plan access and homepage
- **Context:** The participant confirmed this is a single-user app and directed that every visitor see all plans without authentication.
- **Options considered:** Continue indexing private links in each browser or use public plan IDs and a database-backed list.
- **Choice:** List all plans with one API request and open plans by their existing IDs. **Why:** The same plans and saved progress are available from every browser.
- **Agent's role:** The agent replaced the local index and bearer routes with public ID routes and a database summary query. **Commits:** `4b3f90a`.
- **Looking back:** PostgreSQL integration tests covered listing and saved progress. Chromium verified creation, retry, and reopening from a fresh context with browser storage disabled.
