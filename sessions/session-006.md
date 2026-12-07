# Break down plan milestone 3

> Read [docs](docs/) plan files.\
> Create a new subdirectory, then split plan step #3 into small implementation tasks, and put each of these tasks into its own file.\
> Mention as much details as you can for each step, directory structure, file names, design patterns, DB schema/queries, APIs, packages used, class names .. etc. anything that will help me to understand the final outcome of this step.\
> Don't make too many steps, and make each of them reviewable, the plan and the generated code. \
> Plan milestone #3 only, don't plan the other steps yet.\
> Don't make any assumptions, always ask for clarifications.

<details><summary>5 previous messages</summary>

> I’ll read the plans in `docs/` and the affected module contracts, then flag any decisions that need your input before I draft milestone 3.
>
> Which technical design should the milestone 3 plan specify?
> - Three tasks (Recommended): PostgreSQL storage, bearer API and catalog, then React editor. Store one profile per plan with ordered skill rows, add profile data to GET /api/plans/current, and use PUT /api/plans/current/profile with a version check for saves.
> - Three tasks with separate profile endpoints: same storage and editor, with GET and PUT /api/plans/current/profile and a version check.
>
> How should the manual profile form start and represent experience?
> - Prefill the editable goal from the opening message. Keep experience as optional free text, display a blank answer as unknown, and require an explicit “No prior skills” choice to save an empty skill list. Use beginner, intermediate, and advanced.
> - Start with an empty goal. Keep the other form rules from the first option.
>
> How should typed skill names match the catalog and handle duplicates?
> - Search by name and match a unique case-insensitive exact name to its catalog ID. Let learners select suggestions, preserve unmatched names as custom skills, and reject duplicates within a profile.
> - Attach a catalog ID only when a suggestion is explicitly selected. Preserve other names as custom skills and reject duplicates within a profile.
>
> **Which technical design should the milestone 3 plan specify?**
>
> Three tasks (Recommended): PostgreSQL storage, bearer API and catalog, then React editor. Store one profile per plan with ordered skill rows, add profile data to GET /api/plans/current, and use PUT /api/plans/current/profile with a version check for saves.
>
> **How should the manual profile form start and represent experience?**
>
> Prefill the editable goal from the opening message. Keep experience as optional free text, display a blank answer as unknown, and require an explicit “No prior skills” choice to save an empty skill list. Use beginner, intermediate, and advanced.
>
> **How should typed skill names match the catalog and handle duplicates?**
>
> Search by name and match a unique case-insensitive exact name to its catalog ID. Let learners select suggestions, preserve unmatched names as custom skills, and reject duplicates within a profile.
>
> You confirmed the three-task split, the form defaults, and the catalog matching rules. I’ll write each task with its file changes, data contract, and a separate verification point.
>
> <details><summary>Edited 3 files, ran 2 commands</summary>
>
> - Ran `sed -n '1,85p' .worklog/README.md; rg -n 'kick|Dec|Day ' README.md .worklog/README.md; cat src/http/middleware/mod.rs; cat build.rs; git log -5 --format='%h %cs %s'`
> - Wrote `./.worklog/README.md` (+12 -0)
> - Wrote `./docs/03-skill-profile.md` (+12 -0)
> - Ran ``cat > docs/03-skill-profile/03-confirm-and-edit-profiles-in-the-browser.md <<'EOF'
> # 3. Confirm and edit profiles in the browser
>
> **Review outcome.** A learner can start with the saved opening message, enter a profile manually, and open the saved profile in review mode. They can cancel a draft, confirm edits, or reopen the same values in a private browser window. Use the [current-plan and save endpoints](02-expose-profile-api-and-catalog.md) with a synthetic conversation.
>
> ## Files and state ownership
>
> | Planned file | Responsibility |
> |---|---|
> | `resources/js/pages/SavedPlan.tsx` | Accept the `skillCatalog` Inertia prop. Extend the ready state for the existing fragment-keyed `Conversation` component with `profile: ConfirmedProfile \\| null`. Insert the profile panel between Conversation and Learning path, pass the first stored learner message as the initial goal, and expose a callback to refetch the current plan after a conflict. |
> | `resources/js/profiles/types.ts` | Define `SkillLevel`, `CatalogSkill`, `ProfileSkill`, `ConfirmedProfile`, `ProfileDraft`, and `SaveProfileRequest` matching the [API contract](02-expose-profile-api-and-catalog.md#http-contract). Draft rows have a stable local key and can have an unset level. Confirmed rows carry the server's name, catalog ID or null, and level. |
> | `resources/js/profiles/ProfilePanel.tsx` | Switch between `review` and `edit` modes. Own the latest confirmed profile, draft version, submit request, and error state. Render saved goal, experience, and skills, or mount `ProfileForm` when editing. |
> | `resources/js/profiles/ProfileForm.tsx` | Render the controlled goal and experience textareas, the explicit **No prior skills** checkbox, skill name and level fields, add/remove actions, catalog suggestions, and **Confirm profile** and **Cancel** actions. Send draft changes and the submit event to the panel. |
>
> Use the installed React, TypeScript, Inertia, and Tailwind packages. Native form elements, `fetch`, and `AbortController` cover submission and network handling. The existing `resources/js/workspace/ProfileSummary.tsx` couples the scripted sample profile with its gap rationale. The saved-plan panel has its own inputs and review layout.
>
> ## Learner flow
>
> 1. **Open an unconfirmed plan.** When the bearer GET shows `profile: null`, enter edit mode. Seed the goal with the first stored learner message and keep it editable. Start experience blank, leave the zero-skills checkbox clear, and let **Add skill** create individual rows. Explain in the experience label or hint that leaving it blank means unknown. If the first learner message is absent, display an empty goal so the learner can supply one.
> 2. **Enter skill evidence.** Offer case-insensitive name suggestions from `skillCatalog` as a list of native buttons below the active skill field. Use each button to set that row's catalog ID and name, then return focus to the row. Typing in the name field clears the selected ID. Accept arbitrary skill text and let the server apply its exact-match rules. Require the learner to choose Beginner, Intermediate, or Advanced for each skill. Use stable local row keys so removing a row preserves input and focus in neighboring rows. Offer **No prior skills** when the skill list is empty. Selecting it disables **Add skill** until it is cleared.
> 3. **Confirm.** Send a same-origin `PUT` with `Authorization: Bearer <token>`, `Content-Type: application/json`, and `Accept: application/json`. Send the draft's expected version, fields, and ordered rows. Guard repeat submits while a save is pending. On `200`, use the response as the review snapshot, announce success, and move focus to the profile heading. Review shows the full goal and experience, the saved skill names and levels in order, **Experience unknown** for null, and **No prior skills** for a confirmed empty list. Preserve line breaks in the read-only text.
> 4. **Edit or cancel.** **Edit profile** clones the current confirmed values into the form and uses their version. **Cancel** discards the edit locally and returns to review, with focus at the profile heading. For a first confirmation, cancelling the draft restores the prefilled goal and clears unsaved fields. Disable cancel during a pending save so it cannot imply an in-flight write was undone.
> 5. **Handle invalid or failed saves.** A `422` leaves the editor and input visible, associates server messages with their fields using `aria-describedby` and `aria-invalid`, and focuses the first invalid field or the error summary. Keep skill row order and bind indexed errors to the submitted rows. Clear outdated indexed errors when rows change. For a network or server failure, retain the input and offer another submit. On `409`, retain the draft and show an explicit **Discard draft and load latest** action. Fetch the current plan only when the learner takes that action. If the read fails, keep the draft and allow retry. If it succeeds, show the newest review snapshot. Treat a `404` on save as an unavailable plan with a link to **New plan**.
> 6. **Reopen and switch plans.** Reuse the fragment-keyed boundary in `SavedPlan.tsx`. Each fragment owns its draft, pending requests, errors, and confirmed snapshot. Abort outstanding GET and PUT requests on unmount and ignore late responses. A write the server committed before a fragment change will appear when that plan is reopened. Keep the token in the fragment and bearer header. Existing conversation and link controls remain available on the loaded page.
>
> ## Browser acceptance
>
> Use the [local Compose setup](../../README.md#local-development) and synthetic text.
>
> | Action | Evidence to review |
> |---|---|
> | Create a plan with “Build my first FastAPI API.” Enter three years building APIs, type REST API, select Laravel, and set both levels to Intermediate. Confirm and reload. | The goal starts prefilled and stays editable. The API stores IDs 377 and 4. Review shows the complete goal, experience, and both skills in entry order. The same bearer link opens that review in a private window. |
> | Edit REST API to Advanced, then cancel. Edit it again and confirm. Open a different plan. | Cancel sends no PUT and preserves Intermediate. Confirmation returns Advanced in review. The other plan keeps its own saved values. |
> | Enter “Build a Gleam CLI that counts lines in a file,” SQL at Intermediate, and Gleam at Beginner. | SQL resolves to 92. Gleam remains a custom skill. Both skill names, levels, and the free-form goal survive reload. |
> | On a fresh plan leave experience blank, select **No prior skills**, and confirm with a nonblank goal. Then try removing the goal from the saved profile. | Review shows unknown experience and no prior skills. The empty goal receives a field error and the previously saved profile survives reload. |
> | Open the same profile in two tabs and edit it in both. Save tab A, then save tab B. Separately, interrupt a save and retry after reconnecting. | The stale draft stays visible until the learner chooses to load the latest profile. A failed save leaves the typed values visible. If an interrupted write actually committed, the retry gets a conflict and loading latest shows the committed profile. |
> | Switch between two fragments during a delayed save. Try the form at 375 CSS pixels by keyboard, including suggestions, removing rows, submitting invalid data, and cancelling. | The second plan stays on screen and receives no feedback or draft values from the first. Focus, labels, and errors remain reachable without horizontal scrolling. |
>
> Run `docker compose exec app npm run types:check` and `docker compose exec app cargo test --locked`. Reopen the scripted workspace at `/` and run the existing create, copy, and revisit flow. Update the [browser contract](../../resources/README.md) and [test contract](../../tests/README.md) with verified behavior. If the root README describes the current workspace, update its [local walkthrough](../../README.md#local-development) as part of this task.
> EOF
> wc -l .worklog/README.md docs/03-skill-profile/*.md
> git status --short
> git diff --check``
> - Wrote `./docs/03-skill-profile/02-expose-profile-api-and-catalog.md` (+1 -1)
>
> </details>
</details>

Split [milestone 3](./docs/03-skill-profile.md) into three implementation tasks, each with its own review checkpoint.

1. [Store confirmed profiles](./docs/03-skill-profile/01-store-confirmed-profiles.md) covers the PostgreSQL schema, migration, Rust types, ordered skill queries, and tests for rollback and stale writes.
2. [Expose the profile API and skill catalog](./docs/03-skill-profile/02-expose-profile-api-and-catalog.md) specifies bearer authorization, JSON payloads, validation, catalog matching, and HTTP tests.
3. [Confirm and edit profiles in the browser](./docs/03-skill-profile/03-confirm-and-edit-profiles-in-the-browser.md) maps the React components and form state, then defines browser checks for cancellation, failed saves, and reopening a plan.

The plan delivers the public skill catalog through the existing Inertia page and keeps a stale draft visible until the learner chooses to load the latest profile. The agreed design is recorded as [D5](./.worklog/README.md#d5-store-one-confirmed-profile-per-plan).

Verified the task index and local links. This change covers milestone 3 planning only.

> Looks simple, let's implement this

<details><summary>5 previous messages</summary>

> I’ll implement the three tasks in order, then verify the storage, API, and browser flow against the milestone plan.
>
> <details><summary>Edited 7 files, ran 4 commands</summary>
>
> - Ran `docker compose exec -T app cargo check --locked`
> - Wrote `./src/http/handlers/mod.rs` (+1 -0)
> - Wrote `./src/http/handlers/plans.rs` (+26 -8)
> - Wrote `./src/lib.rs` (+1 -0)
> - Wrote `./src/plans.rs` (+13 -8)
> - Wrote `./src/routes/api.rs` (+2 -1)
> - Ran `cat [local path redacted] rg -n 'pub use .*axum|pub use .*extract' [local path redacted] cat src/http/middleware/handle_inertia_requests.rs; sed -n '221,252p' [local path redacted]`
> - Wrote `./src/http/handlers/plans.rs` (+4 -5)
> - Wrote `./src/http/handlers/profiles.rs` (+8 -3)
> - Wrote `./src/http/handlers/plans.rs` (+10 -4)
> - Wrote `./src/http/handlers/profiles.rs` (+2 -7)
> - Ran ``cat > resources/js/profiles/ProfileForm.tsx <<'EOF'
> import { useRef, useState, type FormEvent } from 'react';
> import { skillLevels, type CatalogSkill, type ProfileDraft, type SkillLevel } from './types';
>
> interface ProfileFormProps {
>     draft: ProfileDraft;
>     catalog: CatalogSkill[];
>     errors: Record<string, string | undefined>;
>     pending: boolean;
>     saving: boolean;
>     canSubmit: boolean;
>     canCancel: boolean;
>     onChange: (draft: ProfileDraft) => void;
>     onSubmit: (event: FormEvent<HTMLFormElement>) => void;
>     onCancel: () => void;
> }
>
> const inputClass = 'mt-1 block w-full rounded-md border border-slate-400 p-2';
> const linkClass = 'font-medium text-teal-800 underline disabled:opacity-60';
>
> function FieldError({ id, message }: { id: string; message?: string }) {
>     return message ? <p id={id} className="mt-1 text-sm text-red-800">{message}</p> : null;
> }
>
> export default function ProfileForm({
>     draft, catalog, errors, pending, saving, canSubmit, canCancel, onChange, onSubmit, onCancel,
> }: ProfileFormProps) {
>     const [activeSkill, setActiveSkill] = useState<number | null>(null);
>     const nextKey = useRef(draft.skills.length);
>
>     function updateSkill(key: number, changes: Partial<Omit<ProfileDraft['skills'][number], 'key'>>) {
>         onChange({
>             ...draft,
>             skills: draft.skills.map(skill => skill.key === key ? { ...skill, ...changes } : skill),
>         });
>     }
>
>     return (
>         <form noValidate onSubmit={onSubmit} className="space-y-4">
>             <fieldset disabled={pending} className="min-w-0 space-y-4 disabled:opacity-70">
>                 <div>
>                     <label htmlFor="profile-goal" className="font-medium">Goal</label>
>                     <textarea id="profile-goal" className={inputClass} rows={3} required value={draft.goal}
>                         aria-invalid={Boolean(errors.goal)} aria-describedby={errors.goal ? 'profile-goal-error' : undefined}
>                         onChange={event => onChange({ ...draft, goal: event.target.value })} />
>                     <FieldError id="profile-goal-error" message={errors.goal} />
>                 </div>
>                 <div>
>                     <label htmlFor="profile-experience" className="font-medium">Relevant experience</label>
>                     <textarea id="profile-experience" className={inputClass} rows={3} value={draft.experience}
>                         aria-invalid={Boolean(errors.experience)}
>                         aria-describedby={errors.experience ? 'profile-experience-hint profile-experience-error' : 'profile-experience-hint'}
>                         onChange={event => onChange({ ...draft, experience: event.target.value })} />
>                     <p id="profile-experience-hint" className="mt-1 text-sm text-slate-600">Leave blank if your experience is unknown.</p>
>                     <FieldError id="profile-experience-error" message={errors.experience} />
>                 </div>
>                 <fieldset className="min-w-0 space-y-3" aria-describedby={errors.skills ? 'profile-skills-error' : undefined}>
>                     <legend className="font-medium">Skills</legend>
>                     {draft.skills.map((skill, index) => {
>                         const nameId = `profile-skill-${skill.key}`;
>                         const nameError = errors[`skills.${index}.name`] ?? errors[`skills.${index}.catalogId`];
>                         const levelError = errors[`skills.${index}.level`];
>                         const query = skill.name.trim().toLowerCase();
>                         const suggestions = activeSkill === skill.key && query && skill.catalogId === null
>                             ? catalog.filter(item => item.name.toLowerCase().includes(query)).slice(0, 6)
>                             : [];
>
>                         return (
>                             <fieldset key={skill.key} className="min-w-0 space-y-3 rounded-md border border-slate-200 p-3">
>                                 <legend className="px-1 text-sm font-medium">Skill {index + 1}</legend>
>                                 <div onBlur={event => {
>                                     if (!event.currentTarget.contains(event.relatedTarget)) setActiveSkill(null);
>                                 }}>
>                                     <label htmlFor={nameId} className="text-sm font-medium">Skill name</label>
>                                     <input id={nameId} className={inputClass} autoComplete="off" required value={skill.name}
>                                         aria-invalid={Boolean(nameError)} aria-describedby={nameError ? `${nameId}-error` : undefined}
>                                         onFocus={() => setActiveSkill(skill.key)}
>                                         onChange={event => {
>                                             setActiveSkill(skill.key);
>                                             updateSkill(skill.key, { name: event.target.value, catalogId: null });
>                                         }} />
>                                     <FieldError id={`${nameId}-error`} message={nameError} />
>                                     {suggestions.length > 0 && (
>                                         <ul aria-label="Matching catalog skills" className="mt-2 flex flex-wrap gap-2">
>                                             {suggestions.map(suggestion => (
>                                                 <li key={suggestion.id}>
>                                                     <button type="button" className="rounded-md border border-slate-300 px-2 py-1 text-sm text-teal-800"
>                                                         onClick={event => {
>                                                             updateSkill(skill.key, { name: suggestion.name, catalogId: suggestion.id });
>                                                             const field = event.currentTarget.form?.elements.namedItem(nameId);
>                                                             if (field instanceof HTMLInputElement) field.focus();
>                                                             setActiveSkill(null);
>                                                         }}>{suggestion.name}</button>
>                                                 </li>
>                                             ))}
>                                         </ul>
>                                     )}
>                                 </div>
>                                 <div>
>                                     <label htmlFor={`${nameId}-level`} className="text-sm font-medium">Skill level</label>
>                                     <select id={`${nameId}-level`} className={inputClass} required value={skill.level}
>                                         aria-invalid={Boolean(levelError)} aria-describedby={levelError ? `${nameId}-level-error` : undefined}
>                                         onChange={event => updateSkill(skill.key, { level: event.target.value as SkillLevel | '' })}>
>                                         <option value="">Choose a level</option>
>                                         {Object.entries(skillLevels).map(([level, label]) => <option key={level} value={level}>{label}</option>)}
>                                     </select>
>                                     <FieldError id={`${nameId}-level-error`} message={levelError} />
>                                 </div>
>                                 <button type="button" className={linkClass} aria-label={`Remove skill ${index + 1}`}
>                                     onClick={() => onChange({ ...draft, skills: draft.skills.filter(row => row.key !== skill.key) })}>
>                                     Remove skill
>                                 </button>
>                             </fieldset>
>                         );
>                     })}
>                     {draft.skills.length === 0 && (
>                         <label className="flex items-center gap-2">
>                             <input type="checkbox" checked={draft.noPriorSkills}
>                                 aria-invalid={Boolean(errors.noPriorSkills)}
>                                 aria-describedby={errors.noPriorSkills ? 'profile-no-skills-error' : undefined}
>                                 onChange={event => onChange({ ...draft, noPriorSkills: event.target.checked })} />
>                             No prior skills
>                         </label>
>                     )}
>                     <FieldError id="profile-no-skills-error" message={errors.noPriorSkills} />
>                     <FieldError id="profile-skills-error" message={errors.skills} />
>                     <button type="button" className={linkClass} disabled={draft.noPriorSkills} onClick={() => {
>                         const key = nextKey.current++;
>                         onChange({ ...draft, skills: [...draft.skills, { key, name: '', catalogId: null, level: '' }] });
>                     }}>Add skill</button>
>                 </fieldset>
>                 <div className="flex flex-wrap items-center gap-4">
>                     <button type="submit" disabled={!canSubmit} className="rounded-md bg-teal-800 px-4 py-2 font-medium text-white disabled:opacity-60">
>                         {saving ? 'Saving…' : 'Confirm profile'}
>                     </button>
>                     <button type="button" disabled={!canCancel} className={linkClass} onClick={onCancel}>Cancel</button>
>                 </div>
>             </fieldset>
>         </form>
>     );
> }
> EOF``
> - Wrote `./resources/js/pages/SavedPlan.tsx` (+36 -14)
> - Ran `rg -n 'pub (async )?fn (put|http|where_|prop|has)\b|macro_rules!.*methods' [local path redacted] [local path redacted] | head -35; cat [local path redacted] | head -110; cat src/http/handlers/plans.rs`
>
> </details>
>
> The profile storage, bearer API, and React editor are in place. I’m checking that stale or failed saves preserve the last confirmed profile and leave the learner’s draft available.
>
> <details><summary>Edited 3 files, ran a command</summary>
>
> - Wrote `./tests/plan_links.rs` (+9 -4)
> - Ran `node [temporary path redacted]`
> - Wrote `./resources/js/profiles/ProfileForm.tsx` (+30 -7)
> - Wrote `./resources/js/profiles/ProfilePanel.tsx` (+1 -0)
>
> </details>
>
> All 17 Rust tests passed, and the migration is applied locally. Chromium exposed a form bug where closing a suggestion list could move the Add skill button during a click. I fixed the layout shift and am rerunning the browser checks.
</details>

Implemented milestone 3. Learners can confirm an editable goal, record experience and proficiency levels, and add catalog or custom skills. The confirmed profile reopens through the saved plan link. Cancelling discards draft changes, and stale edits preserve the newer saved profile.

Applied the PostgreSQL migration locally. All 17 Rust tests and the TypeScript check passed. Chromium verified private-window reopening, keyboard skill selection, failed-save recovery, and two-tab edit conflicts.

The [work log](./.worklog/README.md#d5-store-one-confirmed-profile-per-plan) records the implementation. The changes are uncommitted. Commit trailer `Decision: D5`.
