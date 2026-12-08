import { useEffect, useRef, useState } from 'react';
import { retryLearningPath, saveTaskOutcome, type SavedPlanData } from '../intake/api';
import type { LearningPath, TaskOutcome } from './types';

interface SavedLearningPathProps {
    token: string;
    data: SavedPlanData;
    onUpdate: (data: SavedPlanData) => void;
}

type PathAction = { kind: 'generate' } | { kind: 'record'; taskId: string; outcome: TaskOutcome };

const taskLabels = {
    next: ['Next', 'bg-brand text-on-brand'],
    available: ['Available', 'bg-brand-soft text-brand'],
    blocked: ['Blocked', 'bg-caution-soft text-caution'],
    remaining: ['Remaining', 'bg-canvas text-muted'],
    completed: ['Completed', 'bg-success-soft text-success'],
    already_known: ['Already known', 'bg-success-soft text-success'],
};

function PathProgress({ path, onJump }: { path: LearningPath; onJump?: () => void }) {
    const { completed, alreadyKnown, remaining } = path.progress;
    const addressed = completed + alreadyKnown;
    const total = addressed + remaining;
    let totalMinutes = 0;
    let coveredMinutes = 0;
    for (const task of path.tasks) {
        totalMinutes += task.estimatedMinutes;
        if (task.status !== 'remaining') coveredMinutes += task.estimatedMinutes;
    }

    return (
        <div className="space-y-3 rounded-control bg-canvas p-4">
            <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 text-sm">
                <h3 className="font-semibold">{remaining === 0 ? 'Path finished' : 'Path progress'}</h3>
                <p className="font-semibold text-brand tabular-nums">{coveredMinutes} of {totalMinutes} estimated min covered</p>
            </div>
            <progress className={`goal-progress ${remaining === 0 ? 'text-success' : ''}`}
                aria-label="Estimated minutes covered" value={coveredMinutes} max={totalMinutes}
                aria-valuetext={`${coveredMinutes} of ${totalMinutes} estimated minutes covered`} />
            <div role="status" className="space-y-1 text-sm">
                <p className="font-medium">{addressed} of {total} exercises addressed</p>
                <p className="text-muted">{completed} completed, {alreadyKnown} already known, {remaining} remaining</p>
            </div>
            {onJump && (
                <button type="button" className="text-link text-sm" onClick={onJump}>
                    Jump to next exercise
                </button>
            )}
        </div>
    );
}

export default function SavedLearningPath({ token, data, onUpdate }: SavedLearningPathProps) {
    const { path, profile, analysis } = data;
    const [pending, setPending] = useState<PathAction | null>(null);
    const [error, setError] = useState('');
    const request = useRef<AbortController | null>(null);
    const nextExercise = useRef<HTMLHeadingElement>(null);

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
        <section className="space-y-4" aria-labelledby="path">
            <div className="surface-panel space-y-4">
                <h2 id="path" className="section-title">Learning path</h2>
                {working && <p role="status" className="text-muted">Generating your exercises…</p>}
                {error && <p role="alert" className="text-danger">{error}</p>}
                {ready && <>
                    <div className="space-y-1">
                        <p className="font-medium wrap-anywhere">{path.goal}</p>
                        {path.paceMinutes !== null && <p className="text-sm text-muted">Practice sessions of up to {path.paceMinutes} minutes</p>}
                    </div>
                    {stale && (
                        <p role="status" className="rounded-md bg-caution-soft p-3 text-caution">
                            This saved path uses an earlier gap analysis or profile and is read-only.
                        </p>
                    )}
                    {path.tasks.length > 0
                        ? <PathProgress path={path}
                            onJump={!stale && path.nextTaskId ? () => nextExercise.current?.focus() : undefined} />
                        : <p className="text-muted">Your profile met every requirement in this analysis, so no exercises are needed.</p>}
                </>}
                {!ready && !working && <>
                    {path?.status === 'failed' && <p role="alert" className="text-danger">Couldn’t generate exercises. Your profile and gap analysis are saved.</p>}
                    {!hasCurrentAnalysis
                        ? <p className="text-muted">Your learning path hasn’t been generated yet. A current gap analysis is needed first.</p>
                        : !path && covered
                          ? <p className="text-muted">Your profile meets every requirement, so no exercises are needed.</p>
                          : <button type="button" onClick={() => void submit({kind: 'generate'})} className="button-primary">
                                {path?.status === 'failed' || error ? 'Retry path generation' : 'Generate exercises'}
                            </button>}
                </>}
            </div>
            {ready && path.tasks.length > 0 && (
                <ol role="list" aria-label="Exercises in path order" className="space-y-4">
                    {path.tasks.map(task => {
                        const next = !stale && path.nextTaskId === task.id;
                        const blocked = task.unmetPrerequisiteIds.length > 0;
                        const available = task.status === 'remaining' && !blocked && !stale;
                        const state = task.status === 'remaining'
                            ? (next ? 'next' : blocked ? 'blocked' : available ? 'available' : 'remaining')
                            : task.status;
                        const [label, tone] = taskLabels[state];
                        const prerequisites = blocked ? task.unmetPrerequisiteIds : task.prerequisiteIds;
                        const saving = pending?.kind === 'record' && pending.taskId === task.id;

                        return (
                            <li key={task.id} className={`surface-panel space-y-4 ${next ? 'border-brand-line border-s-4 border-s-brand' : ''}`}>
                                <div className="space-y-2">
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <span className={`status-pill ${tone}`}>{label}</span>
                                        <span className="shrink-0 rounded-full bg-canvas px-2.5 py-1 text-xs font-semibold text-muted tabular-nums">
                                            <span className="sr-only">Estimated practice time </span>{task.estimatedMinutes} min
                                        </span>
                                    </div>
                                    <h3 ref={next ? nextExercise : undefined} tabIndex={next ? -1 : undefined}
                                        className="text-lg leading-snug font-semibold wrap-anywhere">{task.action}</h3>
                                    <p className="text-sm wrap-anywhere text-muted">
                                        <span className="font-medium text-brand">Skill</span> · {task.gapSkill}
                                    </p>
                                </div>
                                <dl className="space-y-2 text-sm wrap-anywhere">
                                    <div>
                                        <dt className="font-semibold">Finish when</dt>
                                        <dd className="text-muted">{task.finishCondition}</dd>
                                    </div>
                                    {task.prerequisiteIds.length > 0 && (
                                        <div>
                                            <dt className={`font-semibold ${blocked ? 'text-caution' : ''}`}>
                                                {blocked ? 'Requires' : 'Prerequisites met'}
                                            </dt>
                                            <dd className="text-muted">{prerequisites.map(id => titles.get(id)).join(', ')}</dd>
                                        </div>
                                    )}
                                </dl>
                                {available && (
                                    <div className="flex flex-wrap items-center gap-x-3 gap-y-2 border-t border-line pt-4">
                                        <button type="button" disabled={pending !== null}
                                            onClick={() => void submit({ kind: 'record', taskId: task.id, outcome: 'completed' })}
                                            className={next ? 'button-primary' : 'button-secondary'}>
                                            Done
                                        </button>
                                        <button type="button" disabled={pending !== null}
                                            onClick={() => void submit({ kind: 'record', taskId: task.id, outcome: 'already_known' })}
                                            className="text-link min-h-11 px-2 text-sm">
                                            Already know this
                                        </button>
                                        {saving && <span role="status" className="text-sm text-muted">Saving…</span>}
                                    </div>
                                )}
                            </li>
                        );
                    })}
                </ol>
            )}
        </section>
    );
}
