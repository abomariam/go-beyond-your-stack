import { skillLevels, type SavedProfile } from './types';

export default function ProfileSummary({ profile }: { profile: SavedProfile }) {
    return (
        <section className="min-w-0 space-y-2.5 md:pr-6" aria-labelledby="profile-heading">
            <h2 id="profile-heading" className="text-sm font-semibold">Skill profile</h2>
            <p className="font-medium wrap-anywhere">{profile.goal}</p>
            {profile.experience && <p className="text-sm text-muted wrap-anywhere">{profile.experience}</p>}
            {profile.skills.length > 0 ? (
                <ul aria-label="Current skills" className="flex flex-wrap gap-1.5">
                    {profile.skills.map(skill => (
                        <li key={skill.name} className="max-w-full rounded-control bg-brand-soft px-2.5 py-1 text-xs wrap-anywhere">
                            <span className="font-medium">{skill.name}</span>
                            <span className="text-muted"> · {skillLevels[skill.level]}</span>
                        </li>
                    ))}
                </ul>
            ) : (
                <p className="text-sm text-muted">{profile.noPriorSkills ? 'No prior skills' : 'Prior skills unknown'}</p>
            )}
        </section>
    );
}
