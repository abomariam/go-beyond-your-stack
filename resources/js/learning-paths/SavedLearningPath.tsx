import { useEffect, useRef, useState } from 'react';
import { retryLearningPath, type SavedPlanData } from '../intake/api';

interface SavedLearningPathProps {
    token: string;
    data: SavedPlanData;
    onUpdate: (data: SavedPlanData) => void;
}

export default function SavedLearningPath({ token, data, onUpdate }: SavedLearningPathProps) {
    const { path, profile, analysis } = data;
    const [pending, setPending] = useState(false);
    const [error, setError] = useState(false);
    const request = useRef<AbortController | null>(null);

    useEffect(() => () => request.current?.abort(), []);

    async function retry() {
        if (request.current) return;
        const controller = new AbortController();
        request.current = controller;
        setPending(true);
        setError(false);
        try {
            const response = await retryLearningPath(token, controller.signal);
            if (!response.ok && response.status !== 409) throw new Error('Path generation request failed');
            const saved = await response.json() as SavedPlanData;
            if (!controller.signal.aborted) onUpdate(saved);
        } catch {
            if (!controller.signal.aborted) setError(true);
        } finally {
            if (!controller.signal.aborted) {
                request.current = null;
                setPending(false);
            }
        }
    }

    const hasCurrentAnalysis = analysis !== undefined && analysis.profileVersion === profile?.version;
    const stale = path && ((profile?.version ?? 0) > path.profileVersion || (analysis?.revision ?? 0) > path.analysisRevision);
    const working = path?.status === 'working' || pending;
    const ready = path?.status === 'ready';
    const covered = hasCurrentAnalysis && analysis.requirements.every(requirement => requirement.status === 'met');
    const titles = new Map(path?.tasks.map(task => [task.id, task.action]));

    return (
        <section className="space-y-4 rounded-xl border border-slate-200 bg-white p-6" aria-labelledby="path">
            <h2 id="path" className="text-xl font-semibold">Learning path</h2>
            {working && <p role="status" className="text-slate-700">Generating your exercises…</p>}
            {ready && (
                <>
                    <p className="break-words font-medium">{path.goal}</p>
                    {stale && (
                        <p role="status" className="rounded-md bg-amber-50 p-3 text-amber-950">
                            These saved results use an earlier gap analysis or profile.
                        </p>
                    )}
                    {path.tasks.length === 0 && (
                        <p className="text-slate-700">Your profile met every requirement in this analysis, so no exercises are needed.</p>
                    )}
                    {path.tasks.length > 0 && (
                        <ol className="space-y-4">
                            {path.tasks.map(task => {
                                const next = path.nextTaskId === task.id;
                                return (
                                    <li key={task.id} className={`space-y-2 rounded-lg border p-4 ${next ? 'border-teal-600 bg-teal-50' : 'border-slate-200'}`}>
                                        <div className="flex flex-wrap items-baseline justify-between gap-2">
                                            <h3 className="break-words text-lg font-semibold">{task.action}</h3>
                                            <span className="text-sm text-slate-700">{task.estimatedMinutes} min</span>
                                        </div>
                                        <p className="break-words text-sm text-slate-700"><strong>Finish when</strong> · {task.finishCondition}</p>
                                        <p className="text-sm text-slate-700"><strong>Skill to practice</strong> · {task.gapSkill}</p>
                                        {task.prerequisiteIds.length > 0
                                            ? <p className="break-words text-sm text-slate-700"><strong>Requires</strong> · {task.prerequisiteIds.map(id => titles.get(id)).join(', ')}</p>
                                            : <p className="text-sm font-semibold text-teal-800">{next ? 'Next' : 'Available'}</p>}
                                    </li>
                                );
                            })}
                        </ol>
                    )}
                </>
            )}
            {!ready && !working && (
                <>
                    {path?.status === 'failed' && <p role="alert" className="text-red-800">Couldn’t generate exercises. Your profile and gap analysis are saved.</p>}
                    {error && <p role="alert" className="text-red-800">Couldn’t reach path generation. Try again.</p>}
                    {!hasCurrentAnalysis
                        ? <p className="text-slate-700">Your learning path hasn’t been generated yet. A current gap analysis is needed first.</p>
                        : !path && covered
                          ? <p className="text-slate-700">Your profile meets every requirement, so no exercises are needed.</p>
                          : <button type="button" onClick={() => void retry()} className="rounded-md bg-teal-800 px-4 py-2 font-medium text-white">
                                {path?.status === 'failed' || error ? 'Retry path generation' : 'Generate exercises'}
                            </button>}
                </>
            )}
        </section>
    );
}
