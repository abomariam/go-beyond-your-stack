import { useEffect, useRef, useState } from 'react';
import { fetchCurrentPlan, completeTask, type SavedPlanData } from '../chat/api';

interface SavedLearningPathProps {
    planId: string;
    data: SavedPlanData;
    onUpdate: (data: SavedPlanData) => void;
}

const taskLabels = {
    next: ['Next', 'bg-brand text-on-brand'],
    available: ['Available', 'bg-brand-soft text-brand'],
    blocked: ['Blocked', 'bg-caution-soft text-caution'],
    completed: ['Completed', 'bg-success-soft text-success'],
};

export default function SavedLearningPath({ planId, data, onUpdate }: SavedLearningPathProps) {
    const { path } = data;
    const [pendingTaskId, setPendingTaskId] = useState<string | null>(null);
    const [error, setError] = useState('');
    const request = useRef<AbortController | null>(null);
    const nextExercise = useRef<HTMLHeadingElement>(null);

    useEffect(() => () => request.current?.abort(), []);

    async function complete(taskId: string) {
        if (request.current) return;
        const controller = new AbortController();
        request.current = controller;
        setPendingTaskId(taskId);
        setError('');
        try {
            const response = await completeTask(planId, taskId, controller.signal);
            if (response.status === 404) {
                const latest = await fetchCurrentPlan(planId, controller.signal);
                if (!latest.ok) throw new Error('Plan refresh failed');
                onUpdate(await latest.json() as SavedPlanData);
                setError('That exercise has changed. The current path is shown below.');
                return;
            }
            if (!response.ok && response.status !== 409) throw new Error('Progress request failed');
            const { progressError, ...saved } = await response.json() as SavedPlanData & { progressError?: string };
            if (!controller.signal.aborted) {
                onUpdate(saved);
                if (progressError) setError(progressError);
            }
        } catch {
            if (!controller.signal.aborted) {
                setError('Couldn’t save your progress. Try again.');
            }
        } finally {
            if (!controller.signal.aborted) {
                request.current = null;
                setPendingTaskId(null);
            }
        }
    }

    const titles = new Map(path?.tasks.map(task => [task.id, task.title]));

    return (
        <section className="space-y-4" aria-labelledby="path">
            <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-2">
                <h2 id="path" className="section-title">Exercises</h2>
                {path?.nextTaskId && (
                    <button type="button" className="text-link text-sm" onClick={() => nextExercise.current?.focus()}>
                        Jump to next exercise
                    </button>
                )}
            </div>
            {error && <p role="alert" className="text-danger">{error}</p>}
            {!path && <p className="text-muted">{data.chat.status === 'working'
                ? 'The assistant is working on your request.'
                : 'Your exercises will appear here once the assistant has enough information.'}</p>}
            {path?.tasks.length === 0 && <p className="text-muted">Your current skills cover this goal. There are no exercises to complete.</p>}
            {path && path.tasks.length > 0 && (
                <ol role="list" aria-label="Exercises in path order" className="space-y-4">
                    {path.tasks.map(task => {
                        const next = path.nextTaskId === task.id;
                        const blocked = task.unmetPrerequisiteIds.length > 0;
                        const available = task.status === 'remaining' && !blocked;
                        const state = task.status === 'remaining'
                            ? (next ? 'next' : blocked ? 'blocked' : 'available')
                            : task.status;
                        const [label, tone] = taskLabels[state];
                        const saving = pendingTaskId === task.id;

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
                                        className="text-lg leading-snug font-semibold wrap-anywhere">{task.title}</h3>
                                    <p className="text-sm wrap-anywhere text-muted">
                                        <span className="font-medium text-brand">Skill</span> · {task.gapSkill}
                                    </p>
                                </div>
                                <p className="text-sm whitespace-pre-line wrap-anywhere text-muted">{task.description}</p>
                                {blocked && (
                                    <dl className="text-sm wrap-anywhere">
                                        <dt className="font-semibold text-caution">Requires</dt>
                                        <dd className="text-muted">
                                            {task.unmetPrerequisiteIds.map(id => titles.get(id)).join(', ')}
                                        </dd>
                                    </dl>
                                )}
                                {available && (
                                    <div className="flex flex-wrap items-center gap-x-3 gap-y-2 border-t border-line pt-4">
                                        <button type="button" disabled={pendingTaskId !== null}
                                            onClick={() => void complete(task.id)}
                                            className={next ? 'button-primary' : 'button-secondary'}>
                                            Done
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
