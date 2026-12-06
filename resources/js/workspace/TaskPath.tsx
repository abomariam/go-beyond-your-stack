import { useRef } from 'react';
import type { StatusById, TaskOutcome, summarizeProgress } from './progress';
import type { SampleAnalysis, SampleTask, TaskId } from './sample';

interface TaskPathProps {
    tasks: readonly SampleTask[];
    gaps: SampleAnalysis['gaps'];
    progress: ReturnType<typeof summarizeProgress>;
    statusById: StatusById;
    onRecordOutcome: (taskId: TaskId, outcome: TaskOutcome) => void;
    onReset: () => void;
}

const outcomeLabels = { completed: 'Completed', already_known: 'Already known' };

export default function TaskPath({ tasks, gaps, progress, statusById, onRecordOutcome, onReset }: TaskPathProps) {
    const { counts, nextId, unmetById } = progress;
    const pathTitle = useRef<HTMLHeadingElement>(null);

    return (
        <section
            aria-labelledby="path-title"
            className="min-w-0 rounded-xl border border-slate-200 bg-white p-6 sm:p-8 md:row-span-2"
        >
            <h2 id="path-title" ref={pathTitle} tabIndex={-1} className="text-xl font-semibold">
                Learning path
            </h2>
            <div role="status" aria-atomic="true" className="mt-2 text-sm text-slate-700">
                {counts.remaining === 0 && <p className="font-semibold text-teal-800">Path finished</p>}
                <p>
                    {counts.completed} completed, {counts.already_known} already known, {counts.remaining} remaining
                </p>
                {nextId && <span className="sr-only">Exercise {nextId} is next.</span>}
            </div>
            <a href="#path-reason" className="mt-2 inline-block text-sm font-medium text-teal-800 underline">
                Why this path?
            </a>
            <ol className="mt-5 space-y-4">
                {tasks.map((task) => {
                    const isNext = task.id === nextId;
                    const unmet = unmetById.get(task.id) ?? [];
                    const status = statusById[task.id];
                    const eligible = status === 'remaining' && unmet.length === 0;
                    return (
                        <li
                            key={task.id}
                            className={`rounded-lg border p-4 ${isNext ? 'border-teal-600 bg-teal-50' : 'border-slate-200'}`}
                        >
                            <div className="flex flex-wrap items-baseline justify-between gap-2 text-sm">
                                <span className="font-semibold">Exercise {task.id}</span>
                                <span className="text-slate-600">{task.estimatedMinutes} min</span>
                            </div>
                            <h3 className="mt-2 text-lg font-semibold leading-snug">{task.action}</h3>
                            <p className="mt-2 text-sm leading-relaxed text-slate-700">
                                <strong>Finish when</strong> · {task.finishCondition}
                            </p>
                            <p className="mt-3 text-sm text-slate-600">Gap · {gaps[task.gapId].label}</p>
                            <p className="mt-1 text-sm font-medium">
                                {isNext && <span className="mr-2 text-teal-800">Next</span>}
                                {unmet.length > 0
                                    ? `Blocked · Requires ${unmet.join(', ')}`
                                    : task.prerequisiteIds.length
                                      ? `Prerequisite met · ${task.prerequisiteIds.join(', ')}`
                                      : 'No prerequisites'}
                            </p>
                            {status !== 'remaining' && (
                                <p className="mt-2 font-semibold text-teal-800">{outcomeLabels[status]}</p>
                            )}
                            {eligible && (
                                <div className="mt-4 flex flex-wrap gap-2">
                                    <button
                                        type="button"
                                        onClick={() => onRecordOutcome(task.id, 'completed')}
                                        className="rounded-lg border border-teal-800 bg-teal-800 px-4 py-2.5 text-sm font-semibold text-white hover:bg-teal-900"
                                    >
                                        Done
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => onRecordOutcome(task.id, 'already_known')}
                                        className="rounded-lg border border-teal-800 bg-white px-4 py-2.5 text-sm font-semibold text-teal-800 hover:bg-teal-50"
                                    >
                                        Already know this
                                    </button>
                                </div>
                            )}
                        </li>
                    );
                })}
            </ol>
            <button
                type="button"
                onClick={() => {
                    onReset();
                    pathTitle.current?.focus();
                }}
                className="mt-5 rounded-lg border border-slate-300 px-4 py-2.5 text-sm font-medium text-slate-700 hover:bg-slate-50"
            >
                Reset sample
            </button>
        </section>
    );
}
