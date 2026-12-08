import { useCallback, useEffect, useState, useSyncExternalStore } from 'react';
import AppHeader from '../AppHeader';
import GapSummary from '../gaps/GapSummary';
import { rememberGoal } from '../goalHistory';
import IntakeChat from '../intake/IntakeChat';
import { fetchCurrentPlan, type SavedPlanData } from '../intake/api';
import SavedLearningPath from '../learning-paths/SavedLearningPath';
import PathHistory from '../learning-paths/PathHistory';
import RevisionPanel from '../learning-paths/RevisionPanel';
import ProfilePanel from '../profiles/ProfilePanel';
import type { CatalogSkill, ConfirmedProfile } from '../profiles/types';

type ConversationState =
    | { status: 'loading' | 'missing' | 'failed' }
    | ({ status: 'ready' } & SavedPlanData);

function subscribeToFragment(onChange: () => void) {
    window.addEventListener('hashchange', onChange);
    return () => window.removeEventListener('hashchange', onChange);
}

function readToken() {
    return window.location.hash.slice(1);
}

function planLink(token: string) {
    return '/plans/view#' + token;
}

export default function SavedPlan({ skillCatalog }: { skillCatalog: CatalogSkill[] }) {
    const token = useSyncExternalStore(subscribeToFragment, readToken, () => null);
    return (
        <>
            <AppHeader />
            <main className="app-frame space-y-6 py-6 sm:py-8">
                <header className="flex flex-wrap items-center justify-between gap-4 border-b border-line pb-6">
                    <h1 className="page-title">Saved plan</h1>
                    <a href="/plans/new" className="button-secondary">New plan</a>
                </header>
                {token === null ? <p role="status">Loading conversation…</p> :
                    <Conversation key={token} token={token} skillCatalog={skillCatalog} />}
            </main>
        </>
    );
}

function Conversation({ token, skillCatalog }: { token: string; skillCatalog: CatalogSkill[] }) {
    const [transcript, setTranscript] = useState<ConversationState>({ status: token ? 'loading' : 'missing' });
    const [attempt, setAttempt] = useState(0);
    const [copied, setCopied] = useState(false);
    const [manualLink, setManualLink] = useState('');
    const [manual, setManual] = useState(false);
    const openingGoal = transcript.status === 'ready'
        ? transcript.messages.find(message => message.role === 'learner')?.body ?? ''
        : '';
    const profile = transcript.status === 'ready' ? transcript.profile : null;
    const goal = profile?.goal ?? openingGoal;
    const profileVersion = profile?.version ?? 0;

    useEffect(() => {
        rememberGoal(planLink(token), goal, profileVersion);
    }, [token, goal, profileVersion]);

    const updatePlan = useCallback((data: SavedPlanData) => {
        setTranscript(current => {
            if (current.status !== 'ready') return { ...data, status: 'ready' };

            const next = { ...data, status: 'ready' as const };
            if (current.profile && (!data.profile || current.profile.version > data.profile.version)) {
                next.profile = current.profile;
                next.intake = undefined;
            }
            if (current.analysis && current.analysis.revision > (data.analysis?.revision ?? 0)) {
                next.analysis = current.analysis;
            }
            if (current.path?.status === 'ready' && (
                data.path?.status !== 'ready' || current.path.revision > data.path.revision
                || (current.path.revision === data.path.revision && current.path.progress.remaining < data.path.progress.remaining)
            )) {
                next.path = current.path;
            }
            if ((current.pathHistory?.length ?? 0) > (data.pathHistory?.length ?? 0)) {
                next.pathHistory = current.pathHistory;
                next.carriedCompleted = current.carriedCompleted;
            }
            if (current.revision && (!data.revision || BigInt(current.revision.id) > BigInt(data.revision.id)
                || (current.revision.id === data.revision.id && current.messages.length > data.messages.length))) {
                next.revision = current.revision;
            }
            if (current.messages.length > data.messages.length) {
                next.messages = current.messages;
                next.chat = current.chat;
                if (!next.profile) next.intake = current.intake;
            }
            return next;
        });
    }, []);

    function profileSaved(profile: ConfirmedProfile) {
        setTranscript(current => current.status === 'ready' ? { ...current, profile, intake: undefined } : current);
    }

    useEffect(() => {
        if (!token) return;
        const controller = new AbortController();
        async function load() {
            let result: ConversationState;
            try {
                const response = await fetchCurrentPlan(token, controller.signal);
                if (response.status === 404) {
                    result = { status: 'missing' };
                } else if (response.ok) {
                    const data = await response.json() as SavedPlanData;
                    result = { ...data, status: 'ready' };
                } else {
                    result = { status: 'failed' };
                }
            } catch {
                result = { status: 'failed' };
            }
            if (!controller.signal.aborted) setTranscript(result);
        }
        void load();
        return () => controller.abort();
    }, [token, attempt]);

    async function loadLatestProfile(signal: AbortSignal) {
        const response = await fetchCurrentPlan(token, signal);
        if (!response.ok) throw new Error('Could not load the current plan');
        const { profile } = await response.json() as SavedPlanData;
        return profile;
    }

    async function copyLink() {
        const link = new URL(planLink(token), window.location.origin);
        try {
            await navigator.clipboard.writeText(link.href);
            setManualLink('');
            setCopied(true);
        } catch {
            setCopied(false);
            setManualLink(link.href);
        }
    }

    if (transcript.status === 'missing') return <h2 className="section-title">Plan not found</h2>;
    if (transcript.status === 'failed') {
        return (
            <div className="space-y-3">
                <p role="alert">Couldn’t load this conversation.</p>
                <button type="button" className="text-link" onClick={() => {
                    setTranscript({ status: 'loading' });
                    setAttempt(previous => previous + 1);
                }}>Retry</button>
            </div>
        );
    }
    if (transcript.status !== 'ready') return <p role="status">Loading conversation…</p>;

    const assistantDraft = manual ? undefined : transcript.intake?.draft ?? undefined;
    return (
        <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_clamp(20rem,32vw,23rem)] lg:grid-rows-[auto_1fr]">
            <div className="min-w-0 space-y-4">
                <button type="button" className="button-secondary lg:hidden"
                    onClick={() => document.getElementById('conversation')?.focus()}>
                    Open conversation
                </button>
                <RevisionPanel token={token} revision={transcript.revision} onUpdate={updatePlan} />
                <SavedLearningPath token={token} data={transcript} onUpdate={updatePlan} />
            </div>
            <aside className="min-w-0 lg:sticky lg:top-6 lg:col-start-2 lg:row-span-2 lg:row-start-1" aria-label="Plan assistant">
                <IntakeChat token={token} data={transcript} manual={manual} onUpdate={updatePlan} onManual={setManual} />
            </aside>
            <div className="min-w-0 space-y-6">
                {(!transcript.intake || manual || assistantDraft) && (
                    <ProfilePanel key={manual ? 'manual' : 'chat'} token={token} catalog={skillCatalog}
                        initialProfile={transcript.profile} assistantDraft={assistantDraft}
                        initialGoal={openingGoal}
                        loadLatestProfile={loadLatestProfile} onSaved={profileSaved} />
                )}
                {transcript.profile && <GapSummary analysis={transcript.analysis} profileVersion={transcript.profile.version} />}
                <PathHistory history={transcript.pathHistory} completed={transcript.carriedCompleted} />
                <section className="space-y-3 border-t border-line pt-5" aria-label="Plan link">
                    <p className="text-sm text-muted">Keep this link to return to your plan. Anyone with it can read the conversation and edit the profile.</p>
                    <button type="button" onClick={copyLink} className="button-primary">
                        Copy plan link
                    </button>
                    <p role="status">{copied ? 'Plan link copied.' : ''}</p>
                    {manualLink && (
                        <label className="block text-sm font-medium">
                            Select and copy your plan link
                            <input readOnly value={manualLink} onFocus={event => event.target.select()}
                                className="mt-2 form-control" />
                        </label>
                    )}
                </section>
            </div>
        </div>
    );
}
