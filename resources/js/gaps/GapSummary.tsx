import { skillLevels } from '../profiles/types';
import type { GapAnalysis } from './types';

const coverageLabels = { met: 'Meets target', partial: 'Some experience transfers', missing: 'Skill to build' };

export default function GapSummary({ analysis, profileVersion }: { analysis?: GapAnalysis; profileVersion: number }) {
    const gaps = analysis?.requirements.filter(requirement => requirement.status !== 'met').length ?? 0;
    return (
        <section className="space-y-4 rounded-xl border border-slate-200 bg-white p-6" aria-labelledby="gap-summary">
            <h2 id="gap-summary" className="text-xl font-semibold">Why this path?</h2>
            {analysis ? (
                <>
                    <p className="break-words font-medium">{analysis.goal}</p>
                    {analysis.profileVersion !== profileVersion && (
                        <p role="status" className="rounded-md bg-amber-50 p-3 text-amber-950">
                            This analysis uses an earlier profile. Ask the assistant to rerun it when you’re ready.
                        </p>
                    )}
                    <p className="text-slate-700">{gaps === 0 ? 'Your profile meets every requirement. There are no skill gaps for this goal.'
                        : `${gaps} ${gaps === 1 ? 'requirement needs' : 'requirements need'} practice.`}</p>
                    <ul className="divide-y divide-slate-200">
                        {analysis.requirements.map(requirement => (
                            <li key={requirement.id} className="space-y-2 py-4">
                                <div className="flex flex-wrap items-baseline justify-between gap-x-3">
                                    <h3 className="break-words font-semibold">{requirement.skill}</h3>
                                    <p className="text-sm font-medium text-teal-800">{coverageLabels[requirement.status]}</p>
                                </div>
                                <p className="text-sm text-slate-700">{skillLevels[requirement.targetLevel]} target</p>
                                <p className="break-words">{requirement.rationale}</p>
                                {requirement.evidence.length > 0 && (
                                    <p className="break-words text-sm text-slate-700">
                                        <span className="font-medium">From your profile </span>
                                        {requirement.evidence.map(skill => `${skill.name} (${skillLevels[skill.level]})`).join(', ')}
                                    </p>
                                )}
                                {requirement.experienceQuote && (
                                    <blockquote className="border-l-2 border-teal-300 pl-3 text-sm text-slate-700">{requirement.experienceQuote}</blockquote>
                                )}
                                {requirement.remainingOutcome && (
                                    <p className="break-words"><span className="font-medium">Practice outcome </span>{requirement.remainingOutcome}</p>
                                )}
                            </li>
                        ))}
                    </ul>
                </>
            ) : <p className="text-slate-700">Ask the assistant what you still need to learn for your goal.</p>}
        </section>
    );
}
