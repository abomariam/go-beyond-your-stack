import { useEffect, useState } from 'react';
import AppHeader from '../AppHeader';
import GoalCard from '../GoalCard';
import { fetchGoalDetails, readGoalHistory, type GoalDetails, type GoalSummary, type SavedGoal } from '../goalHistory';

type GoalRow = SavedGoal & { details?: GoalDetails };

function creationTime(row: GoalRow) {
    return typeof row.details === 'object' ? row.details.goal.createdAt : row.savedAt;
}

function Overview({ goals }: { goals: GoalRow[] }) {
    const summaries = goals.map(goal => goal.details).filter((details): details is GoalSummary => typeof details === 'object');
    const paths = summaries.flatMap(summary => summary.path?.status === 'ready' ? [summary.path] : []);
    const inProgress = paths.filter(path => !path.readOnly && path.progress.remaining > 0).length;
    const practiced = paths.reduce((count, path) => count + path.progress.completed, 0);
    const stats = [
        { label: 'Saved goals', value: goals.length },
        { label: 'Paths in progress', value: summaries.length === goals.length ? inProgress : '—' },
        { label: 'Tasks completed', value: summaries.length === goals.length ? practiced : '—' },
    ];

    return (
        <dl className="surface-panel grid grid-cols-3 divide-x divide-line px-0 py-4 sm:py-5">
            {stats.map(({ label, value }) => (
                <div key={label} className="grid min-w-0 grid-rows-[auto_1fr] gap-1 px-3 sm:px-6">
                    <dt className="row-start-2 text-xs leading-tight font-medium text-muted sm:text-sm">{label}</dt>
                    <dd className="row-start-1 font-display text-3xl text-brand tabular-nums">{value}</dd>
                </div>
            ))}
        </dl>
    );
}

export default function Workspace() {
    const [goals, setGoals] = useState<GoalRow[] | null>();
    const [attempt, setAttempt] = useState(0);

    useEffect(() => {
        let controller: AbortController | undefined;
        async function refresh() {
            controller?.abort();
            const request = new AbortController();
            controller = request;
            const saved = readGoalHistory();
            setGoals(saved);
            if (!saved?.length) return;

            const signal = AbortSignal.any([request.signal, AbortSignal.timeout(10_000)]);
            const rows = await Promise.all(saved.map(async goal => ({
                ...goal,
                details: await fetchGoalDetails(goal.token, signal),
            })));
            if (!request.signal.aborted) {
                setGoals(rows.sort((a, b) => creationTime(b) - creationTime(a)));
            }
        }

        function restore(event: PageTransitionEvent) {
            if (event.persisted) void refresh();
        }

        void refresh();
        window.addEventListener('storage', refresh);
        window.addEventListener('pageshow', restore);
        return () => {
            controller?.abort();
            window.removeEventListener('storage', refresh);
            window.removeEventListener('pageshow', restore);
        };
    }, [attempt]);

    const loading = goals === undefined || Boolean(goals?.some(goal => !goal.details));
    const canRetry = goals?.some(goal => goal.details === 'unavailable');

    return (
        <>
            <AppHeader atHome />
            <main className="app-frame space-y-6 py-7 sm:space-y-8 sm:py-10">
                <section className="dashboard-hero flex flex-col items-start justify-between gap-6 sm:flex-row sm:items-center" aria-labelledby="goals-title">
                    <div className="min-w-0">
                        <h1 id="goals-title" className="page-title sm:text-6xl">Your learning goals</h1>
                        <p className="mt-3 max-w-lg text-hero-muted">Pick up where you left off or start learning something new.</p>
                    </div>
                    <a href="/plans/new" className="button-highlight shrink-0">
                        <span aria-hidden="true" className="text-lg leading-none">+</span> New plan
                    </a>
                </section>

                {goals && goals.length > 0 && <Overview goals={goals} />}

                <section aria-labelledby="saved-goals">
                    <div className="mb-3 flex flex-wrap items-baseline justify-between gap-3 sm:mb-4">
                        <h2 id="saved-goals" className="section-title">Saved goals</h2>
                        {canRetry && <button type="button" className="text-link text-sm" onClick={() => setAttempt(value => value + 1)}>Retry loading details</button>}
                    </div>
                    {loading && <p role="status" className={goals?.length ? 'sr-only' : 'text-muted'}>Loading goals…</p>}
                    {goals === null && <p role="status" className="surface-panel text-muted">Goal history is unavailable in this browser.</p>}
                    {goals?.length === 0 && (
                        <div className="surface-panel space-y-2">
                            <h3 className="section-title">No saved goals yet</h3>
                            <p className="text-muted">Start a plan or open a saved plan link to see it here.</p>
                        </div>
                    )}
                    {goals && goals.length > 0 && (
                        <ul role="list" className="grid gap-4 md:grid-cols-2">
                            {goals.map(row => (
                                <li key={row.token} className="min-w-0">
                                    <GoalCard saved={row} details={row.details} />
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            </main>
        </>
    );
}
