import type { SampleAnalysis, SampleProfile } from './sample';

interface ProfileSummaryProps {
    profile: SampleProfile;
    analysis: SampleAnalysis;
}

export default function ProfileSummary({ profile, analysis }: ProfileSummaryProps) {
    return (
        <section aria-labelledby="profile-title" className="rounded-xl border border-slate-200 bg-white p-6 sm:p-8">
            <h2 id="profile-title" className="text-xl font-semibold">
                Confirmed sample profile
            </h2>
            <p className="mt-3 font-medium">{profile.goal}</p>
            <p className="mt-1 text-slate-700">{profile.experience}</p>
            <ul className="mt-4 divide-y divide-slate-100">
                {profile.skills.map((skill) => (
                    <li key={skill.catalogId} className="flex justify-between gap-3 py-2 text-sm">
                        <span>{skill.name}</span>
                        <span className="text-slate-600">{skill.level}</span>
                    </li>
                ))}
            </ul>
            <h3 id="path-reason" tabIndex={-1} className="mt-6 border-t border-slate-200 pt-5 text-lg font-semibold">
                Why this path?
            </h3>
            <p className="mt-2 leading-relaxed text-slate-700">{analysis.credit}</p>
            <dl className="mt-4 space-y-4">
                {Object.values(analysis.gaps).map((gap) => (
                    <div key={gap.catalogId}>
                        <dt className="font-medium">{gap.label}</dt>
                        <dd className="mt-1 leading-relaxed text-slate-700">{gap.reason}</dd>
                    </div>
                ))}
            </dl>
        </section>
    );
}
