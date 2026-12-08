# Open and share a plan

**New plan** saves the learner’s opening message and navigates to the new plan link. The browser starts the first coaching turn automatically. Each plan keeps its own conversation, profile, path, and progress.

1. Create a plan for FastAPI and another for building a CLI. Return to each link and verify it restores the matching conversation.
2. Open the homepage in a private window, find the plan in **Saved goals**, and verify that opening it restores the plan.
3. Interrupt a saved-plan read, then retry. Open two plan addresses and verify that each shows its own conversation and path.
4. Open a link with an unknown plan ID. Check that the page reports the missing plan without showing any saved data.

The browser page and API requests use the plan ID in the URL. See the [HTTP contract](../src/README.md#http-contract) and [plan link tests](../tests/plan_links.rs).
