# Open and share a plan

**New plan** saves the learner’s opening message and navigates to the new plan link. The browser starts the first coaching turn automatically. Each plan keeps its own conversation, profile, path, and progress.

1. Create a plan for FastAPI and another for building a CLI. Return to each link and verify it restores the matching conversation.
2. Open the saved plan’s browser address in a private window and verify that it restores the plan without an account.
3. Interrupt a saved-plan read, then retry. Switch between two plan fragments while a fetch is pending and verify that each shows only its own data.
4. Open a link with an unissued token. Check that the page reports the missing plan without showing any saved data.

The plan token is in the URL fragment on the browser page and in the bearer header on API requests. See the [HTTP contract](../src/README.md#http-contract) and [plan link tests](../tests/plan_links.rs).
