import { useId } from 'react';
import type { GoalDetails, GoalSummary, SavedGoal } from './goalHistory';

const dateFormat = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' });

function status(summary: GoalSummary): [label: string, classes: string] {
    const { path, goal } = summary;
    if (path?.readOnly) return ['Path needs updating', 'bg-caution-soft text-caution'];
    if (path?.status === 'working') return ['Building path', 'bg-brand-soft text-brand'];
    if (path?.status === 'failed') return ['Path needs a retry', 'bg-caution-soft text-caution'];
    if (path?.status === 'ready') {
        return path.progress.remaining === 0
            ? ['Complete', 'bg-success-soft text-success']
            : ['In progress', 'bg-brand-soft text-brand'];
    }
    return goal.hasProfile
        ? ['Ready to plan', 'bg-brand-soft text-brand']
        : ['Setting up', 'bg-caution-soft text-caution'];
}

function minutesLabel(minutes: number) {
    if (minutes < 60) return minutes + ' min';
    const hours = Math.floor(minutes / 60);
    const remainder = minutes % 60;
    return remainder ? hours + ' hr ' + remainder + ' min' : hours + ' hr';
}

function TaskProgress({ path }: { path: NonNullable<GoalSummary['path']> }) {
    const { completed, alreadyKnown, remaining } = path.progress;
    const total = completed + alreadyKnown + remaining;
    const addressed = completed + alreadyKnown;
    const percentage = total === 0 || remaining === 0 ? 100 : Math.min(99, Math.round(addressed / total * 100));
    const progressLabel = useId();

    if (total === 0) {
        return <p className="rounded-control bg-success-soft px-3 py-2 text-sm text-success">No tasks needed for this goal.</p>;
    }

    return (
        <div className="space-y-2.5">
            <div className="flex items-baseline justify-between gap-3 text-sm">
                <p id={progressLabel} className="font-semibold">{addressed} of {total} tasks addressed</p>
                <p className="font-semibold text-brand tabular-nums">{percentage}%</p>
            </div>
            <progress
                className={'goal-progress ' + (remaining === 0 ? 'text-success' : '')}
                aria-labelledby={progressLabel}
                value={addressed}
                max={total}
            />
            <p className="flex flex-wrap gap-x-3 gap-y-1 text-sm text-muted">
                <span>{completed} done</span>
                <span>{alreadyKnown} already known</span>
                {remaining > 0 && <span>{minutesLabel(path.remainingMinutes)} left</span>}
            </p>
        </div>
    );
}

export default function GoalCard({ saved, details }: { saved: SavedGoal; details?: GoalDetails }) {
    const titleId = useId();
    const summary = typeof details === 'object' ? details : undefined;
    const path = summary?.path;
    const created = summary ? new Date(summary.goal.createdAt) : null;
    const [label, tone] = summary ? status(summary) : details === 'missing'
        ? ['Plan unavailable', 'bg-danger-soft text-danger']
        : details === 'unavailable' ? ['Details unavailable', 'bg-caution-soft text-caution']
          : ['Loading details…', 'bg-brand-soft text-brand'];
    const action = path?.nextTask ? 'Resume path' : 'Open plan';

    return (
        <article aria-labelledby={titleId} className="surface-panel flex h-full min-w-0 flex-col gap-4">
            <div className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                <span className={'status-pill ' + tone}>{label}</span>
                {created && <time className="text-sm text-muted" dateTime={created.toISOString()}>Created {dateFormat.format(created)}</time>}
            </div>
            <h3 id={titleId} className="section-title wrap-anywhere">{summary?.goal.title ?? saved.goal}</h3>
            {path?.status === 'ready' && <TaskProgress path={path} />}
            {summary && path?.status !== 'ready' && (
                <p className="text-sm text-muted">
                    {path?.status === 'working' ? 'Exercises are being generated.'
                        : path?.status === 'failed' ? 'Open the plan to retry generation.'
                        : summary.goal.hasProfile ? 'Ask the assistant to find the skills you need.'
                          : 'Confirm your skill profile to start planning.'}
                </p>
            )}
            {path?.nextTask && (
                <p className="rounded-control bg-brand-soft px-3 py-2 text-sm wrap-anywhere text-ink">
                    <span className="font-semibold text-brand">Next task</span> · {path.nextTask}
                </p>
            )}
            {details !== 'missing' && (
                <div className="mt-auto border-t border-line pt-3.5">
                    <a
                        href={saved.planUrl}
                        className="button-secondary"
                        aria-label={action + ': ' + (summary?.goal.title ?? saved.goal)}
                    >
                        {action} <span aria-hidden="true">→</span>
                    </a>
                </div>
            )}
        </article>
    );
}
