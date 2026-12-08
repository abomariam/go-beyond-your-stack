import { useCallback, useEffect, useState, useSyncExternalStore } from 'react';
import AppHeader from '../AppHeader';
import { rememberGoal } from '../goalHistory';
import CoachChat from '../chat/CoachChat';
import { fetchCurrentPlan, type SavedPlanData } from '../chat/api';
import PathProgress from '../learning-paths/PathProgress';
import SavedLearningPath from '../learning-paths/SavedLearningPath';
import ProfileSummary from '../profiles/ProfileSummary';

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

export default function SavedPlan() {
    const token = useSyncExternalStore(subscribeToFragment, readToken, () => null);
    return (
        <>
            <AppHeader showNewPlan />
            <main className="app-frame space-y-6 py-6 sm:py-8">
                {token === null ? <p role="status">Loading conversation…</p> :
                    <Conversation key={token} token={token} />}
            </main>
        </>
    );
}

function Conversation({ token }: { token: string }) {
    const [transcript, setTranscript] = useState<ConversationState>({ status: token ? 'loading' : 'missing' });
    const [attempt, setAttempt] = useState(0);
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

            if (BigInt(current.version) > BigInt(data.version)) return current;
            if (current.version === data.version && current.chat.status === 'failed' && data.chat.status === 'working') {
                return current;
            }
            return { ...data, status: 'ready' };
        });
    }, []);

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

    return (
        <>
            {transcript.profile && transcript.path && (
                <div className="grid gap-y-5 border-b border-line pb-6 md:grid-cols-[minmax(0,3fr)_minmax(0,2fr)] md:divide-x md:divide-line">
                    <ProfileSummary profile={transcript.profile} />
                    <PathProgress path={transcript.path} />
                </div>
            )}
            <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_clamp(20rem,32vw,23rem)]">
                <div className="min-w-0 space-y-4">
                    <button type="button" className="button-secondary lg:hidden"
                        onClick={() => document.getElementById('conversation')?.focus()}>
                        Open conversation
                    </button>
                    <SavedLearningPath token={token} data={transcript} onUpdate={updatePlan} />
                </div>
                <aside className="min-w-0 lg:sticky lg:top-6" aria-label="Plan assistant">
                    <CoachChat token={token} data={transcript} onUpdate={updatePlan} />
                </aside>
            </div>
        </>
    );
}
