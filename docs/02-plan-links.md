# 02 · Start and revisit plans

**Outcome.** A learner can save an opening goal, copy the plan link, and return to the same conversation from another browser.

**Starting point.** Use a minimal Inertia page or the workspace from [01](01-workspace.md). An empty migrated test database is sufficient. This slice serves the saved conversation before planning is available.

## Planning rationale

We considered browser sessions and accounts. The participant asked for one unique link per conversation so learners can return to several independent goals without signing in. A learner must keep the link, and anyone who has it can update that plan.

## Build

- Provide **New plan** and accept a nonempty opening message. Create the plan and its first learner message together in PostgreSQL. Navigate to its canonical URL and expose **Copy plan link**.
- Generate an unguessable random identifier for each link. Treat possession as access to that plan. Scope later reads and writes to the resolved plan, keep bearer links out of logs, and store a digest for lookup. Use synthetic learning details in examples.
- Resolve the link server-side and render the stored conversation, with an empty state for a path awaiting generation. Keep plans independent even when one browser creates several.

## Verify in isolation

Exercise the create and open routes through the [Rust test harness](../tests/README.md), then try one link in a fresh browser session. The LLM is unnecessary.

| Input or action | Expected output |
|---|---|
| Submit a blank opening message | The page asks for a goal and the database gains no plan. |
| Create “Learn FastAPI” and “Build a CLI” | Two distinct links open two distinct opening messages. |
| Paste the first link into a fresh browser session | The FastAPI conversation opens without a login and contains only its own message. |
| Open a well-formed, unknown identifier | A missing-plan page offers a way to start a new plan and reveals no conversation data. |
