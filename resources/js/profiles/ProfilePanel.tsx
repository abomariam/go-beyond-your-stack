import { useEffect, useRef, useState, type FormEvent } from 'react';
import ProfileForm from './ProfileForm';
import { skillLevels, type CatalogSkill, type ConfirmedProfile, type IntakeDraft, type ProfileDraft, type SaveProfileRequest } from './types';

interface ProfilePanelProps {
    token: string;
    initialGoal: string;
    initialProfile: ConfirmedProfile | null;
    assistantDraft?: IntakeDraft;
    catalog: CatalogSkill[];
    loadLatestProfile: (signal: AbortSignal) => Promise<ConfirmedProfile | null>;
    onSaved: (profile: ConfirmedProfile) => void;
}

type Failure =
    | { kind: 'validation'; fields: Record<string, string> }
    | { kind: 'save' | 'conflict' | 'reload' | 'missing' };

function makeDraft(initialGoal: string, profile: ConfirmedProfile | null, assistantDraft?: IntakeDraft): ProfileDraft {
    const fields = profile ?? assistantDraft;
    return {
        goal: fields?.goal ?? initialGoal,
        experience: fields?.experience ?? '',
        noPriorSkills: fields?.noPriorSkills ?? false,
        priorSkillsUnknown: fields?.priorSkillsUnknown ?? false,
        expectedVersion: profile?.version ?? null,
        skills: fields?.skills.map((skill, key) => ({
            catalogId: skill.catalogId, name: skill.name, level: skill.level, key,
            assumed: 'source' in skill && skill.source === 'assumed',
        })) ?? [],
    };
}

export default function ProfilePanel({ token, initialGoal, initialProfile, assistantDraft, catalog, loadLatestProfile, onSaved }: ProfilePanelProps) {
    const [profile, setProfile] = useState(initialProfile);
    const [draft, setDraft] = useState(() => initialProfile ? null : makeDraft(initialGoal, null, assistantDraft));
    const [operation, setOperation] = useState<'save' | 'reload' | null>(null);
    const [failure, setFailure] = useState<Failure | null>(null);
    const [announcement, setAnnouncement] = useState('');
    const heading = useRef<HTMLHeadingElement>(null);
    const errorSummary = useRef<HTMLDivElement>(null);
    const request = useRef<AbortController | null>(null);
    const pending = operation !== null;
    const conflicted = failure?.kind === 'conflict' || failure?.kind === 'reload';
    const unavailable = failure?.kind === 'missing';

    useEffect(() => () => request.current?.abort(), []);

    useEffect(() => {
        if (failure && !pending) errorSummary.current?.focus();
    }, [failure, pending]);

    function showProfile(saved: ConfirmedProfile | null, message: string) {
        setProfile(saved);
        setDraft(saved ? null : makeDraft(initialGoal, null, assistantDraft));
        setFailure(null);
        setAnnouncement(message);
        heading.current?.focus();
    }

    async function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        if (!draft || request.current || conflicted || unavailable) return;

        const input: SaveProfileRequest = {
            ...draft,
            skills: draft.skills.map(({ catalogId, name, level }) => ({ catalogId, name, level })),
        };
        const controller = new AbortController();
        request.current = controller;
        setOperation('save');
        setFailure(null);
        setAnnouncement('');
        try {
            const response = await fetch('/api/plans/current/profile', {
                method: 'PUT',
                headers: {
                    Authorization: `Bearer ${token}`,
                    'Content-Type': 'application/json',
                    Accept: 'application/json',
                },
                signal: controller.signal,
                body: JSON.stringify(input),
            });
            if (controller.signal.aborted) return;
            switch (response.status) {
                case 200: {
                    const { profile: saved } = await response.json() as { profile: ConfirmedProfile };
                    if (!controller.signal.aborted) {
                        showProfile(saved, 'Profile confirmed.');
                        onSaved(saved);
                    }
                    break;
                }
                case 422: {
                    const { errors } = await response.json() as { errors: Record<string, string> };
                    if (!controller.signal.aborted) setFailure({ kind: 'validation', fields: errors });
                    break;
                }
                case 409:
                    setFailure({ kind: 'conflict' });
                    break;
                case 404:
                    setFailure({ kind: 'missing' });
                    break;
                default:
                    setFailure({ kind: 'save' });
            }
        } catch {
            if (!controller.signal.aborted) setFailure({ kind: 'save' });
        } finally {
            if (!controller.signal.aborted) {
                request.current = null;
                setOperation(null);
            }
        }
    }

    async function reload() {
        if (request.current) return;
        const controller = new AbortController();
        request.current = controller;
        setOperation('reload');
        try {
            const latest = await loadLatestProfile(controller.signal);
            if (!controller.signal.aborted) showProfile(latest, 'Latest profile loaded.');
        } catch {
            if (!controller.signal.aborted) setFailure({ kind: 'reload' });
        } finally {
            if (!controller.signal.aborted) {
                request.current = null;
                setOperation(null);
            }
        }
    }

    function cancel() {
        if (request.current || conflicted) return;
        showProfile(profile, 'Draft discarded.');
    }

    function updateDraft(next: ProfileDraft) {
        setDraft(next);
        if (failure?.kind === 'validation' || failure?.kind === 'save') setFailure(null);
        setAnnouncement('');
    }

    return (
        <section className="space-y-4 rounded-xl border border-slate-200 bg-white p-6" aria-labelledby="profile-heading">
            <h2 id="profile-heading" ref={heading} tabIndex={-1} className="text-xl font-semibold">Skill profile</h2>
            <p role="status" className="sr-only">{announcement}</p>
            {failure && (
                <div ref={errorSummary} tabIndex={-1} role="alert" className="space-y-2 rounded-md bg-red-50 p-3 text-red-900">
                    {failure.kind === 'validation' && (failure.fields.expectedVersion ?? 'Review the highlighted fields.')}
                    {failure.kind === 'save' && 'Couldn’t save your profile. Try again.'}
                    {conflicted && (
                        <>
                            <p>{failure.kind === 'reload' ? 'Couldn’t load the latest profile. Your draft is still here.' :
                                'This profile changed. Load the latest profile before saving.'}</p>
                            <button type="button" onClick={reload} disabled={pending} className="font-medium underline">
                                {operation === 'reload' ? 'Loading…' : 'Discard draft and load latest'}
                            </button>
                        </>
                    )}
                    {unavailable && <p>This plan is unavailable. <a href="/plans/new" className="font-medium underline">New plan</a></p>}
                </div>
            )}
            {draft && (
                <ProfileForm
                    draft={draft}
                    catalog={catalog}
                    errors={failure?.kind === 'validation' ? failure.fields : {}}
                    pending={pending}
                    saving={operation === 'save'}
                    canSubmit={!conflicted && !unavailable}
                    canCancel={!conflicted && !unavailable}
                    onChange={updateDraft}
                    onSubmit={submit}
                    onCancel={cancel}
                />
            )}
            {!draft && profile && (
                <>
                    <dl className="space-y-3">
                        <div>
                            <dt className="font-medium">Goal</dt>
                            <dd className="whitespace-pre-wrap break-words">{profile.goal}</dd>
                        </div>
                        <div>
                            <dt className="font-medium">Experience</dt>
                            <dd className="whitespace-pre-wrap break-words">{profile.experience ?? 'Experience unknown'}</dd>
                        </div>
                        <div>
                            <dt className="font-medium">Skills</dt>
                            <dd>
                                {profile.priorSkillsUnknown ? 'Prior skills unknown' : profile.noPriorSkills ? 'No prior skills' : (
                                    <ul className="divide-y divide-slate-100">
                                        {profile.skills.map(skill => (
                                            <li key={skill.catalogId ?? skill.name} className="flex flex-wrap items-baseline justify-between gap-x-4 py-2">
                                                <span className="min-w-0 break-words">{skill.name}</span>
                                                <span className="text-sm text-slate-600">{skillLevels[skill.level]}</span>
                                            </li>
                                        ))}
                                    </ul>
                                )}
                            </dd>
                        </div>
                    </dl>
                    <button type="button" className="font-medium text-teal-800 underline" onClick={() => {
                        setDraft(makeDraft(initialGoal, profile));
                        setAnnouncement('');
                        heading.current?.focus();
                    }}>Edit profile</button>
                </>
            )}
        </section>
    );
}
