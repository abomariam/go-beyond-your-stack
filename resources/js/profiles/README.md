# Saved plan skill profile

[`SavedPlan.tsx`](../pages/SavedPlan.tsx) mounts the profile panel inside the plan's fragment-keyed conversation. It passes the public catalog from Inertia and the opening goal and confirmed snapshot from the bearer read. The panel and its draft are recreated when the fragment changes.

[`ProfilePanel.tsx`](ProfilePanel.tsx) owns the confirmed snapshot, edit draft, and in-flight request. It sends the version from which the draft was made and switches to review using the saved response. A conflict keeps the draft available until the learner chooses to load the latest profile. Changing plans aborts the browser request. If the write already committed, reopening that plan reads the saved result.

[`ProfileForm.tsx`](ProfileForm.tsx) owns skill-row focus and suggestions. Draft rows have stable local keys, and the panel sends the ordered fields without those keys. Suggestions stay in place while the learner moves to another form control so a click cannot shift onto a different target. The server validates catalog identity and supplies the saved display names and validation messages. [`types.ts`](types.ts) describes the draft and API shapes.

See the [Rust HTTP contract](../../../src/README.md#http-contract), [browser acceptance checks](../../../docs/03-skill-profile/03-confirm-and-edit-profiles-in-the-browser.md#browser-acceptance), and [D5](../../../.worklog/README.md#d5-store-one-confirmed-profile-per-plan).
