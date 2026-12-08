import type { CarriedExercise, LearningPath } from './types';

export default function PathHistory({history, completed}: {history?: LearningPath[]; completed?: CarriedExercise[]}) {
    return (
        <>
            {completed && completed.length > 0 && (
                <section aria-labelledby="carried-work" className="space-y-3 rounded-xl border border-slate-200 bg-white p-6">
                    <h2 id="carried-work" className="text-xl font-semibold">Completed work carried forward</h2>
                    <ul className="divide-y divide-slate-200">
                        {completed.map(task => (
                            <li key={task.id} className="break-words py-2">
                                <p className="font-medium">{task.action}</p>
                                <p className="text-sm text-slate-700">{task.finishCondition}</p>
                            </li>
                        ))}
                    </ul>
                </section>
            )}
            {history && history.length > 0 && (
                <section aria-labelledby="path-history" className="space-y-3 rounded-xl border border-slate-200 bg-white p-6">
                    <h2 id="path-history" className="text-xl font-semibold">Earlier paths</h2>
                    {history.map(path => (
                        <details key={path.revision} className="rounded-md border border-slate-200 p-3">
                            <summary className="cursor-pointer break-words font-medium">{path.goal} · Version {path.revision}</summary>
                            <p className="mt-2 text-sm text-slate-700">
                                {path.progress.completed} completed, {path.progress.alreadyKnown} already known, {path.progress.remaining} remaining
                            </p>
                            <ul className="mt-2 list-disc space-y-1 pl-6 text-sm">
                                {path.tasks.map(task => (
                                    <li key={task.id} className="break-words">
                                        {task.action} · {task.status === 'completed' ? 'Completed' : task.status === 'already_known' ? 'Already known' : 'Remaining'}
                                    </li>
                                ))}
                            </ul>
                        </details>
                    ))}
                </section>
            )}
        </>
    );
}
