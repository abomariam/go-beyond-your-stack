import { useState } from 'react';
import ProfileSummary from '../workspace/ProfileSummary';
import SampleChat from '../workspace/SampleChat';
import TaskPath from '../workspace/TaskPath';
import { initialStatuses, recordOutcome, summarizeProgress } from '../workspace/progress';
import { sampleAnalysis, sampleProfile, sampleTasks } from '../workspace/sample';

export default function Workspace() {
    const [revealed, setRevealed] = useState(false);
    const [statusById, setStatusById] = useState(initialStatuses);

    return (
        <main className="min-h-screen bg-slate-50 px-5 py-12 text-slate-900 sm:px-8 sm:py-16">
            <div className="mx-auto max-w-5xl">
                <header className="mb-8 border-b border-slate-200 pb-6">
                    <p className="text-sm font-semibold text-teal-800">Go Beyond Your Stack</p>
                    <div className="mt-2 flex flex-wrap items-center justify-between gap-4">
                        <h1 className="text-4xl font-semibold tracking-tight">Sample workspace</h1>
                        <a href="/plans/new" className="rounded-md bg-teal-800 px-4 py-2 font-medium text-white">
                            New plan
                        </a>
                    </div>
                </header>
                <div className="grid items-start gap-5 md:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
                    <SampleChat revealed={revealed} onSelectGoal={() => setRevealed(true)} />
                    {revealed ? (
                        <>
                            <TaskPath
                                tasks={sampleTasks}
                                gaps={sampleAnalysis.gaps}
                                progress={summarizeProgress(sampleTasks, statusById)}
                                statusById={statusById}
                                onRecordOutcome={(taskId, outcome) =>
                                    setStatusById((previous) => recordOutcome(sampleTasks, previous, taskId, outcome))
                                }
                                onReset={() => setStatusById(initialStatuses)}
                            />
                            <ProfileSummary profile={sampleProfile} analysis={sampleAnalysis} />
                        </>
                    ) : (
                        <section
                            aria-labelledby="path-title"
                            className="rounded-xl border border-slate-200 bg-white p-6 sm:p-8"
                        >
                            <h2 id="path-title" className="text-xl font-semibold">
                                Learning path
                            </h2>
                            <p className="mt-3 leading-relaxed text-slate-700">
                                Select the sample goal in the conversation to get started.
                            </p>
                        </section>
                    )}
                </div>
            </div>
        </main>
    );
}
