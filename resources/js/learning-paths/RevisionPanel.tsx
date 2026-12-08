import { useEffect, useRef, useState } from 'react';
import { submitPathRevision, type SavedPlanData } from '../intake/api';
import type { PathRevision } from './types';

interface RevisionPanelProps {
    token: string;
    revision?: PathRevision;
    onUpdate: (data: SavedPlanData) => void;
}

function pace(minutes: number | null) {
    return minutes === null ? 'No session limit' : `Up to ${minutes} minutes per session`;
}

export default function RevisionPanel({token, revision, onUpdate}: RevisionPanelProps) {
    const [pending, setPending] = useState<'accept' | 'decline' | 'retry' | null>(null);
    const [error, setError] = useState('');
    const request = useRef<AbortController | null>(null);
    useEffect(() => () => request.current?.abort(), []);

    async function submit(action: 'accept' | 'decline' | 'retry') {
        if (!revision || request.current) return;
        const controller = new AbortController();
        request.current = controller;
        setPending(action);
        setError('');
        try {
            const response = await submitPathRevision(token, revision.id, action, controller.signal);
            if (!response.ok && response.status !== 409) throw new Error('Revision request failed');
            const snapshot = await response.json() as SavedPlanData;
            if (!controller.signal.aborted) {
                onUpdate(snapshot);
                if (response.status === 409 && (action === 'retry' || snapshot.revision?.status !== 'stale')) {
                    setError(action === 'retry' && snapshot.analysis?.profileVersion !== snapshot.profile?.version
                        ? 'Ask the assistant to update your gap analysis before refreshing the preview.'
                        : 'The revision changed. Review the latest saved state.');
                }
            }
        } catch {
            if (!controller.signal.aborted) setError('Couldn’t update the revision. Try again.');
        } finally {
            if (!controller.signal.aborted) {
                request.current = null;
                setPending(null);
            }
        }
    }

    if (!revision || revision.status === 'accepted' || revision.status === 'declined') return null;
    const preparing = revision.status === 'working' || pending === 'retry';
    const preview = revision.status === 'ready' ? revision.preview : null;
    const previousTasks = new Map(preview?.previous.tasks.map(task => [task.id, task]));
    const proposedTitles = new Map(preview?.tasks.map(task => [task.key, task.action]));
    const retainedIds = new Set(preview?.tasks.map(task => task.retainedTaskId));
    const removed = preview?.previous.tasks.filter(task => !retainedIds.has(task.id)) ?? [];

    return (
        <section aria-labelledby="revision-title" aria-busy={pending !== null} className="space-y-4 rounded-xl border border-teal-300 bg-white p-6">
            <h2 id="revision-title" className="text-xl font-semibold">Review path revision</h2>
            {!preview && <p className="whitespace-pre-wrap break-words text-sm text-slate-700"><strong>Saved request</strong> · {revision.request}</p>}
            {preparing && <p role="status">Preparing the revision…</p>}
            {!preparing && revision.status === 'failed' && <p role="alert">Couldn’t prepare a revision. Your request, exercises, and progress are saved.</p>}
            {!preparing && revision.status === 'stale' && <p role="alert">Your plan or progress changed. Refresh the preview before accepting.</p>}
            {error && <p role="alert" className="text-red-800">{error}</p>}
            {!preparing && (revision.status === 'failed' || revision.status === 'stale') && (
                <button type="button" disabled={pending !== null} onClick={() => void submit('retry')}
                    className="rounded-md bg-teal-800 px-4 py-2 font-medium text-white disabled:opacity-60">
                    {revision.status === 'stale' ? 'Refresh revision preview' : 'Retry revision'}
                </button>
            )}
            {preview && (
                <>
                    {preview.previous.readOnly && <p className="text-sm text-slate-700">
                        Your updated profile and gap analysis are already saved. Accepting the revision updates the exercises.
                    </p>}
                    <dl className="grid gap-3 sm:grid-cols-2">
                        <div className="rounded-md bg-slate-100 p-3">
                            <dt className="font-medium">Saved goal and pace</dt>
                            <dd className="break-words">{preview.previous.goal}</dd>
                            <dd className="text-sm text-slate-700">{pace(preview.previous.paceMinutes)}</dd>
                        </div>
                        <div className="rounded-md bg-teal-50 p-3">
                            <dt className="font-medium">Proposed goal and pace</dt>
                            <dd className="break-words">{preview.goal}</dd>
                            <dd className="text-sm text-slate-700">{pace(preview.paceMinutes)}</dd>
                        </div>
                    </dl>
                    <p className="text-sm text-slate-700">
                        <strong>Progress after accepting</strong> · {preview.progress.completed} completed, {preview.progress.alreadyKnown} already known, {preview.progress.remaining} remaining
                    </p>
                    {preview.tasks.length === 0 && <p>The current analysis has no remaining skill gaps.</p>}
                    {preview.tasks.length > 0 && (
                        <ol className="space-y-3">
                            {preview.tasks.map(task => {
                                const previous = task.retainedTaskId ? previousTasks.get(task.retainedTaskId) : undefined;
                                return (
                                    <li key={task.key} className="space-y-1 rounded-md border border-slate-200 p-3">
                                        <p className="text-sm font-medium text-teal-800">
                                            {previous ? 'Retained' : 'Added'}
                                            {previous?.status === 'completed' && ' · Completed'}
                                            {previous?.status === 'already_known' && ' · Already known'}
                                        </p>
                                        <h3 className="break-words font-semibold">{task.action}</h3>
                                        <p className="text-sm text-slate-700">
                                            {previous && previous.estimatedMinutes !== task.estimatedMinutes && `Previously ${previous.estimatedMinutes} min · `}
                                            {task.estimatedMinutes} min · {task.gapSkill}
                                        </p>
                                        <p className="break-words text-sm"><strong>Finish when</strong> · {task.finishCondition}</p>
                                        {task.prerequisiteKeys.length > 0 && (
                                            <p className="break-words text-sm"><strong>Requires</strong> · {task.prerequisiteKeys.map(key => proposedTitles.get(key)).join(', ')}</p>
                                        )}
                                    </li>
                                );
                            })}
                        </ol>
                    )}
                    {removed.length > 0 && (
                        <div>
                            <h3 className="font-semibold">Removed from the active path</h3>
                            <ul className="mt-1 list-disc space-y-1 pl-6 text-sm">
                                {removed.map(task => <li key={task.id} className="break-words">
                                    {task.action} · {task.estimatedMinutes} min
                                    {task.status === 'completed' && ' · Completed work carried forward'}
                                </li>)}
                            </ul>
                        </div>
                    )}
                    <div className="flex flex-wrap gap-2">
                        <button type="button" disabled={pending !== null} onClick={() => void submit('accept')}
                            className="rounded-md bg-teal-800 px-4 py-2 font-medium text-white disabled:opacity-60">
                            Accept revision
                        </button>
                        <button type="button" disabled={pending !== null} onClick={() => void submit('decline')}
                            className="rounded-md border border-teal-800 px-4 py-2 font-medium text-teal-800 disabled:opacity-60">
                            Decline revision
                        </button>
                    </div>
                </>
            )}
        </section>
    );
}
