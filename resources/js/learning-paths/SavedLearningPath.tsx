import { useEffect, useRef, useState } from 'react';
import { retryLearningPath, saveTaskOutcome, type SavedPlanData } from '../intake/api';
import type { TaskOutcome } from './types';

interface SavedLearningPathProps {
    token: string;
    data: SavedPlanData;
    onUpdate: (data: SavedPlanData) => void;
}

type PathAction = { kind: 'generate' } | { kind: 'record'; taskId: string; outcome: TaskOutcome };

const outcomeLabels = { completed: 'Completed', already_known: 'Already known' };

export default function SavedLearningPath({ token, data, onUpdate }: SavedLearningPathProps) {
    const { path, profile, analysis } = data;
    const [pending, setPending] = useState<PathAction | null>(null);
    const [error, setError] = useState('');
    const request = useRef<AbortController | null>(null);

    useEffect(() => () => request.current?.abort(), []);

    async function submit(action: PathAction) {
        if (request.current) return;
        const controller = new AbortController();
        request.current = controller;
        setPending(action);
        setError('');
        try {
            const response = action.kind === 'generate'
                ? await retryLearningPath(token, controller.signal)
                : await saveTaskOutcome(token, action.taskId, action.outcome, controller.signal);
            if (!response.ok && response.status !== 409) throw new Error('Path request failed');
            const { progressError, ...saved } = await response.json() as SavedPlanData & { progressError?: string };
            if (!controller.signal.aborted) {
                onUpdate(saved);
                if (progressError) setError(progressError);
            }
        } catch {
            if (!controller.signal.aborted) {
                setError(action.kind === 'generate' ? 'Couldn’t reach path generation. Try again.' : 'Couldn’t save your progress. Try again.');
            }
        } finally {
            if (!controller.signal.aborted) {
                request.current = null;
                setPending(null);
            }
        }
    }

    const hasCurrentAnalysis = analysis !== undefined && analysis.profileVersion === profile?.version;
    const stale = path && (path.readOnly || (profile?.version ?? 0) > path.profileVersion || (analysis?.revision ?? 0) > path.analysisRevision);
    const working = path?.status === 'working' || pending?.kind === 'generate';
    const ready = path?.status === 'ready';
    const covered = hasCurrentAnalysis && analysis.requirements.every(requirement => requirement.status === 'met');
    const titles = new Map(path?.tasks.map(task => [task.id, task.action]));

    return (
        <section className="space-y-4 rounded-xl border border-slate-200 bg-white p-6" aria-labelledby="path">
            <h2 id="path" className="text-xl font-semibold">Learning path</h2>
            {working && <p role="status" className="text-slate-700">Generating your exercises…</p>}
            {error && <p role="alert" className="text-red-800">{error}</p>}
            {ready && (
                <>
                    <p className="break-words font-medium">{path.goal}</p>
                    {path.paceMinutes !== null && <p className="text-sm text-slate-700">Practice sessions of up to {path.paceMinutes} minutes</p>}
                    {stale && (
                        <p role="status" className="rounded-md bg-amber-50 p-3 text-amber-950">
                            This saved path uses an earlier gap analysis or profile and is read-only.
                        </p>
                    )}
                    {path.tasks.length === 0 && (
                        <p className="text-slate-700">Your profile met every requirement in this analysis, so no exercises are needed.</p>
                    )}
                    {path.tasks.length > 0 && (
                        <>
                            <div role="status" aria-atomic="true" className="space-y-1 text-sm text-slate-700">
                                {path.progress.remaining === 0 && <p className="font-semibold text-teal-800">Path finished</p>}
                                <p>{path.progress.completed} completed, {path.progress.alreadyKnown} already known, {path.progress.remaining} remaining</p>
                            </div>
                            <ol className="space-y-4">
                                {path.tasks.map(task => {
                                    const next = !stale && path.nextTaskId === task.id;
                                    const status = task.status;
                                    const remaining = status === 'remaining';
                                    const blocked = task.unmetPrerequisiteIds.length > 0;
                                    const available = remaining && !blocked && !stale;
                                    const saving = pending?.kind === 'record' && pending.taskId === task.id;
                                    return (
                                        <li key={task.id} className={`space-y-2 rounded-lg border p-4 ${next ? 'border-teal-600 bg-teal-50' : 'border-slate-200'}`}>
                                            <div className="flex flex-wrap items-baseline justify-between gap-2">
                                                <h3 className="break-words text-lg font-semibold">{task.action}</h3>
                                                <span className="text-sm text-slate-700">{task.estimatedMinutes} min</span>
                                            </div>
                                            <p className="break-words text-sm text-slate-700"><strong>Finish when</strong> · {task.finishCondition}</p>
                                            <p className="text-sm text-slate-700"><strong>Skill to practice</strong> · {task.gapSkill}</p>
                                            {task.prerequisiteIds.length > 0 && (
                                                <p className="break-words text-sm text-slate-700">
                                                    <strong>{blocked ? 'Requires' : 'Prerequisites met'}</strong> · {(blocked ? task.unmetPrerequisiteIds : task.prerequisiteIds).map(id => titles.get(id)).join(', ')}
                                                </p>
                                            )}
                                            <p className="text-sm font-semibold text-teal-800">
                                                {remaining ? (next ? 'Next' : available ? 'Available' : blocked ? 'Blocked' : 'Remaining') : outcomeLabels[status]}
                                            </p>
                                            {available && (
                                                <div className="flex flex-wrap items-center gap-2">
                                                    <button type="button" disabled={pending !== null}
                                                        onClick={() => void submit({kind: 'record', taskId: task.id, outcome: 'completed'})}
                                                        className="rounded-md bg-teal-800 px-4 py-2 font-medium text-white disabled:opacity-60">
                                                        Done
                                                    </button>
                                                    <button type="button" disabled={pending !== null}
                                                        onClick={() => void submit({kind: 'record', taskId: task.id, outcome: 'already_known'})}
                                                        className="rounded-md border border-teal-800 px-4 py-2 font-medium text-teal-800 disabled:opacity-60">
                                                        Already know this
                                                    </button>
                                                    {saving && <span role="status" className="text-sm text-slate-700">Saving…</span>}
                                                </div>
                                            )}
                                        </li>
                                    );
                                })}
                            </ol>
                        </>
                    )}
                </>
            )}
            {!ready && !working && (
                <>
                    {path?.status === 'failed' && <p role="alert" className="text-red-800">Couldn’t generate exercises. Your profile and gap analysis are saved.</p>}
                    {!hasCurrentAnalysis
                        ? <p className="text-slate-700">Your learning path hasn’t been generated yet. A current gap analysis is needed first.</p>
                        : !path && covered
                          ? <p className="text-slate-700">Your profile meets every requirement, so no exercises are needed.</p>
                          : <button type="button" onClick={() => void submit({kind: 'generate'})} className="rounded-md bg-teal-800 px-4 py-2 font-medium text-white">
                                {path?.status === 'failed' || error ? 'Retry path generation' : 'Generate exercises'}
                            </button>}
                </>
            )}
        </section>
    );
}
