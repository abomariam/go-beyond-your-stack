import { useEffect, useRef, useState, type FormEvent } from 'react';
import { skillLevels, type CatalogSkill, type ProfileDraft, type SkillLevel } from './types';

interface ProfileFormProps {
    draft: ProfileDraft;
    catalog: CatalogSkill[];
    errors: Record<string, string | undefined>;
    pending: boolean;
    saving: boolean;
    canSubmit: boolean;
    canCancel: boolean;
    onChange: (draft: ProfileDraft) => void;
    onSubmit: (event: FormEvent<HTMLFormElement>) => void;
    onCancel: () => void;
}

const inputClass = 'mt-1 block w-full rounded-md border border-slate-400 p-2';
const linkClass = 'font-medium text-teal-800 underline disabled:opacity-60';

function FieldError({ id, message }: { id: string; message?: string }) {
    return message ? <p id={id} className="mt-1 text-sm text-red-800">{message}</p> : null;
}

export default function ProfileForm({
    draft, catalog, errors, pending, saving, canSubmit, canCancel, onChange, onSubmit, onCancel,
}: ProfileFormProps) {
    const [activeSkill, setActiveSkill] = useState<number | null>(null);
    const nextKey = useRef(draft.skills.length);
    const form = useRef<HTMLFormElement>(null);
    const focusTarget = useRef('');

    useEffect(() => {
        if (!focusTarget.current) return;
        const field = form.current?.elements.namedItem(focusTarget.current);
        if (field instanceof HTMLElement) field.focus();
        focusTarget.current = '';
    }, [draft.skills]);

    function updateSkill(key: number, changes: Partial<Omit<ProfileDraft['skills'][number], 'key'>>) {
        onChange({
            ...draft,
            skills: draft.skills.map(skill => skill.key === key ? { ...skill, ...changes } : skill),
        });
    }

    return (
        <form ref={form} noValidate onSubmit={onSubmit} className="space-y-4">
            <fieldset disabled={pending} className="min-w-0 space-y-4 disabled:opacity-70">
                <div>
                    <label htmlFor="profile-goal" className="font-medium">Goal</label>
                    <textarea id="profile-goal" className={inputClass} rows={3} required value={draft.goal}
                        aria-invalid={Boolean(errors.goal)} aria-describedby={errors.goal ? 'profile-goal-error' : undefined}
                        onChange={event => onChange({ ...draft, goal: event.target.value })} />
                    <FieldError id="profile-goal-error" message={errors.goal} />
                </div>
                <div>
                    <label htmlFor="profile-experience" className="font-medium">Relevant experience</label>
                    <textarea id="profile-experience" className={inputClass} rows={3} value={draft.experience}
                        aria-invalid={Boolean(errors.experience)}
                        aria-describedby={errors.experience ? 'profile-experience-hint profile-experience-error' : 'profile-experience-hint'}
                        onChange={event => onChange({ ...draft, experience: event.target.value })} />
                    <p id="profile-experience-hint" className="mt-1 text-sm text-slate-600">Leave blank if your experience is unknown.</p>
                    <FieldError id="profile-experience-error" message={errors.experience} />
                </div>
                <fieldset className="min-w-0 space-y-3" aria-describedby={errors.skills ? 'profile-skills-error' : undefined}>
                    <legend className="font-medium">Skills</legend>
                    {draft.skills.map((skill, index) => {
                        const nameId = `profile-skill-${skill.key}`;
                        const nameError = errors[`skills.${index}.name`] ?? errors[`skills.${index}.catalogId`];
                        const levelError = errors[`skills.${index}.level`];
                        const query = skill.name.trim().toLowerCase();
                        const suggestions = activeSkill === skill.key && query && skill.catalogId === null
                            ? catalog.filter(item => item.name.toLowerCase().includes(query)).slice(0, 6)
                            : [];

                        return (
                            <fieldset key={skill.key} className="min-w-0 space-y-3 rounded-md border border-slate-200 p-3">
                                <legend className="px-1 text-sm font-medium">Skill {index + 1}</legend>
                                <div onKeyDown={event => {
                                    if (event.key === 'Escape') {
                                        if (event.target instanceof HTMLButtonElement) {
                                            const field = form.current?.elements.namedItem(nameId);
                                            if (field instanceof HTMLInputElement) field.focus();
                                        }
                                        setActiveSkill(null);
                                    }
                                }}>
                                    <label htmlFor={nameId} className="text-sm font-medium">Skill name</label>
                                    <input id={nameId} className={inputClass} autoComplete="off" required value={skill.name}
                                        aria-invalid={Boolean(nameError)} aria-describedby={nameError ? `${nameId}-error` : undefined}
                                        onFocus={() => setActiveSkill(skill.key)}
                                        onChange={event => {
                                            setActiveSkill(skill.key);
                                            updateSkill(skill.key, { name: event.target.value, catalogId: null, assumed: false });
                                        }} />
                                    <FieldError id={`${nameId}-error`} message={nameError} />
                                    {suggestions.length > 0 && (
                                        <ul aria-label="Matching catalog skills" className="mt-2 flex flex-wrap gap-2">
                                            {suggestions.map(suggestion => (
                                                <li key={suggestion.id}>
                                                    <button type="button" className="rounded-md border border-slate-300 px-2 py-1 text-sm text-teal-800"
                                                        onClick={event => {
                                                            updateSkill(skill.key, { name: suggestion.name, catalogId: suggestion.id, assumed: false });
                                                            const field = event.currentTarget.form?.elements.namedItem(nameId);
                                                            if (field instanceof HTMLInputElement) field.focus();
                                                            setActiveSkill(null);
                                                        }}>{suggestion.name}</button>
                                                </li>
                                            ))}
                                        </ul>
                                    )}
                                </div>
                                <div>
                                    <label htmlFor={`${nameId}-level`} className="text-sm font-medium">Skill level</label>
                                    <select id={`${nameId}-level`} className={inputClass} required value={skill.level}
                                        aria-invalid={Boolean(levelError)}
                                        aria-describedby={[levelError && `${nameId}-level-error`, skill.assumed && `${nameId}-assumed`].filter(Boolean).join(' ') || undefined}
                                        onChange={event => {
                                            setActiveSkill(null);
                                            updateSkill(skill.key, { level: event.target.value as SkillLevel | '', assumed: false });
                                        }}>
                                        <option value="">Choose a level</option>
                                        {Object.entries(skillLevels).map(([level, label]) => <option key={level} value={level}>{label}</option>)}
                                    </select>
                                    {skill.assumed && <p id={`${nameId}-assumed`} className="mt-1 text-sm text-slate-600">Suggested starting level. Review before confirming.</p>}
                                    <FieldError id={`${nameId}-level-error`} message={levelError} />
                                </div>
                                <button type="button" className={linkClass} aria-label={`Remove skill ${index + 1}`}
                                    onClick={() => {
                                        const neighbor = draft.skills[index + 1] ?? draft.skills[index - 1];
                                        focusTarget.current = neighbor ? `profile-skill-${neighbor.key}` : 'profile-add-skill';
                                        onChange({ ...draft, skills: draft.skills.filter(row => row.key !== skill.key) });
                                    }}>
                                    Remove skill
                                </button>
                            </fieldset>
                        );
                    })}
                    {draft.skills.length === 0 && (
                        <label className="flex items-center gap-2">
                            <input type="checkbox" checked={draft.noPriorSkills}
                                aria-invalid={Boolean(errors.noPriorSkills)}
                                aria-describedby={errors.noPriorSkills ? 'profile-no-skills-error' : undefined}
                                onChange={event => onChange({ ...draft, noPriorSkills: event.target.checked, priorSkillsUnknown: false })} />
                            No prior skills
                        </label>
                    )}
                    <FieldError id="profile-no-skills-error" message={errors.noPriorSkills} />
                    {draft.priorSkillsUnknown && <p className="text-sm text-slate-600">Prior skills are unknown. You can confirm as is, add skills, or select No prior skills.</p>}
                    <FieldError id="profile-skills-error" message={errors.skills} />
                    <FieldError id="profile-unknown-skills-error" message={errors.priorSkillsUnknown} />
                    <button id="profile-add-skill" type="button" className={linkClass} disabled={draft.noPriorSkills} onClick={() => {
                        const key = nextKey.current++;
                        focusTarget.current = `profile-skill-${key}`;
                        onChange({ ...draft, priorSkillsUnknown: false, skills: [...draft.skills, { key, name: '', catalogId: null, level: '' }] });
                    }}>Add skill</button>
                </fieldset>
                <div className="flex flex-wrap items-center gap-4">
                    <button type="submit" disabled={!canSubmit} className="rounded-md bg-teal-800 px-4 py-2 font-medium text-white disabled:opacity-60">
                        {saving ? 'Saving…' : 'Confirm profile'}
                    </button>
                    <button type="button" disabled={!canCancel} className={linkClass} onClick={onCancel}>Cancel</button>
                </div>
            </fieldset>
        </form>
    );
}
