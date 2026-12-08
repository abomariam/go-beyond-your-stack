import { useEffect, useState } from 'react';
import AppHeader from '../AppHeader';
import GoalCard, { type GoalSummary } from '../GoalCard';

function Overview({ goals }: { goals: GoalSummary[] }) {
    const paths = goals.flatMap(goal => goal.path ? [goal.path] : []);
    const inProgress = paths.filter(path => path.progress.remaining > 0).length;
    const practiced = paths.reduce((count, path) => count + path.progress.completed, 0);
    const stats = [
        { label: 'Saved goals', value: goals.length },
        { label: 'Paths in progress', value: inProgress },
        { label: 'Tasks completed', value: practiced },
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
    const [goals, setGoals] = useState<GoalSummary[] | null>();
    const [attempt, setAttempt] = useState(0);

    useEffect(() => {
        let controller: AbortController | undefined;
        async function refresh() {
            controller?.abort();
            const request = new AbortController();
            controller = request;
            try {
                const response = await fetch('/api/plans', {
                    headers: { Accept: 'application/json' },
                    signal: AbortSignal.any([request.signal, AbortSignal.timeout(10_000)]),
                });
                if (!response.ok) throw new Error('Plan list request failed');
                const { plans }: { plans: GoalSummary[] } = await response.json();
                if (!request.signal.aborted) setGoals(plans);
            } catch {
                if (!request.signal.aborted) setGoals(null);
            }
        }

        function restore(event: PageTransitionEvent) {
            if (event.persisted) void refresh();
        }

        void refresh();
        window.addEventListener('pageshow', restore);
        return () => {
            controller?.abort();
            window.removeEventListener('pageshow', restore);
        };
    }, [attempt]);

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
                    <h2 id="saved-goals" className="section-title mb-3 sm:mb-4">Saved goals</h2>
                    {goals === undefined && <p role="status" className="text-muted">Loading goals…</p>}
                    {goals === null && (
                        <div className="surface-panel space-y-3">
                            <p role="alert">Couldn’t load saved goals.</p>
                            <button type="button" className="text-link" onClick={() => {
                                setGoals(undefined);
                                setAttempt(value => value + 1);
                            }}>Retry</button>
                        </div>
                    )}
                    {goals?.length === 0 && (
                        <div className="surface-panel space-y-2">
                            <h3 className="section-title">No saved goals yet</h3>
                            <p className="text-muted">Start a plan to see it here.</p>
                        </div>
                    )}
                    {goals && goals.length > 0 && (
                        <ul role="list" className="grid gap-4 md:grid-cols-2">
                            {goals.map(row => (
                                <li key={row.id} className="min-w-0">
                                    <GoalCard summary={row} />
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            </main>
        </>
    );
}
