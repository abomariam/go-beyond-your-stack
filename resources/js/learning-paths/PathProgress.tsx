import type { LearningPath } from './types';

export default function PathProgress({ path }: { path: LearningPath }) {
    const { completed, remaining } = path.progress;
    let totalMinutes = 0;
    let coveredMinutes = 0;
    for (const task of path.tasks) {
        totalMinutes += task.estimatedMinutes;
        if (task.status !== 'remaining') coveredMinutes += task.estimatedMinutes;
    }

    return (
        <section className="min-w-0 space-y-2.5 border-t border-line pt-5 md:border-t-0 md:pt-0 md:pl-6"
            aria-labelledby="path-progress">
            <h2 id="path-progress" className="text-sm font-semibold">Path progress</h2>
            {totalMinutes > 0 ? (
                <>
                    <div className="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1">
                        <p className="text-xl font-semibold tabular-nums">
                            {completed}<span className="text-sm font-normal text-muted"> of {path.tasks.length} completed</span>
                        </p>
                        <p className="text-xs text-muted tabular-nums">{coveredMinutes} / {totalMinutes} estimated min</p>
                    </div>
                    <progress className={`goal-progress ${remaining === 0 ? 'text-success' : ''}`}
                        aria-label="Estimated practice minutes covered" value={coveredMinutes} max={totalMinutes} />
                    <p role="status" className="text-xs text-muted">
                        {remaining} remaining
                    </p>
                </>
            ) : <p className="text-sm text-muted">Goal covered</p>}
            {path.paceMinutes !== null && (
                <p className="text-xs text-muted">Practice sessions of up to {path.paceMinutes} minutes</p>
            )}
        </section>
    );
}
