import { useEffect, useState, useSyncExternalStore } from 'react';

interface PlanMessage {
    role: string;
    body: string;
}

type Transcript =
    | { status: 'loading' | 'missing' | 'failed' }
    | { status: 'ready'; messages: PlanMessage[] };

function subscribeToFragment(onChange: () => void) {
    window.addEventListener('hashchange', onChange);
    return () => window.removeEventListener('hashchange', onChange);
}

function readToken() {
    return window.location.hash.slice(1);
}

export default function SavedPlan() {
    const token = useSyncExternalStore(subscribeToFragment, readToken, () => null);
    return (
        <main className="min-h-screen bg-slate-50 px-5 py-12 text-slate-900">
            <div className="mx-auto max-w-2xl space-y-6">
                <header className="flex flex-wrap items-center justify-between gap-4 border-b border-slate-200 pb-6">
                    <h1 className="text-4xl font-semibold tracking-tight">Saved plan</h1>
                    <a href="/plans/new" className="font-medium text-teal-800 underline">New plan</a>
                </header>
                {token === null ? <p role="status">Loading conversation…</p> : <Conversation key={token} token={token} />}
            </div>
        </main>
    );
}

function Conversation({ token }: { token: string }) {
    const [transcript, setTranscript] = useState<Transcript>({ status: token ? 'loading' : 'missing' });
    const [attempt, setAttempt] = useState(0);
    const [copied, setCopied] = useState(false);
    const [manualLink, setManualLink] = useState('');

    useEffect(() => {
        if (!token) return;
        const controller = new AbortController();
        async function load() {
            let result: Transcript;
            try {
                const response = await fetch('/api/plans/current', {
                    headers: { Authorization: `Bearer ${token}`, Accept: 'application/json' },
                    signal: controller.signal,
                });
                if (response.status === 404) {
                    result = { status: 'missing' };
                } else if (response.ok) {
                    const { messages } = await response.json();
                    result = { status: 'ready', messages };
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

    async function copyLink() {
        const link = new URL('/plans/view', window.location.origin);
        link.hash = token;
        try {
            await navigator.clipboard.writeText(link.href);
            setManualLink('');
            setCopied(true);
        } catch {
            setCopied(false);
            setManualLink(link.href);
        }
    }

    if (transcript.status === 'missing') return <h2 className="text-xl font-semibold">Plan not found</h2>;
    if (transcript.status === 'failed') {
        return (
            <div className="space-y-3">
                <p role="alert">Couldn’t load this conversation.</p>
                <button type="button" className="font-medium text-teal-800 underline" onClick={() => {
                    setTranscript({ status: 'loading' });
                    setAttempt(previous => previous + 1);
                }}>Retry</button>
            </div>
        );
    }
    if (transcript.status !== 'ready') return <p role="status">Loading conversation…</p>;

    return (
        <>
            <section className="space-y-4 rounded-xl border border-slate-200 bg-white p-6" aria-labelledby="conversation">
                <h2 id="conversation" className="text-xl font-semibold">Conversation</h2>
                <ol className="space-y-4">
                    {transcript.messages.map((message, index) => (
                        <li key={index}>
                            <span className="text-sm font-semibold text-teal-800">
                                {message.role === 'learner' ? 'Learner' : message.role}
                            </span>
                            <p className="mt-1 whitespace-pre-wrap break-words">{message.body}</p>
                        </li>
                    ))}
                </ol>
            </section>
            <section aria-labelledby="path">
                <h2 id="path" className="text-xl font-semibold">Learning path</h2>
                <p className="mt-2 text-slate-700">Your learning path hasn’t been generated yet.</p>
            </section>
            <section className="space-y-3 border-t border-slate-200 pt-5" aria-label="Plan link">
                <p className="text-sm text-slate-700">Keep this link to return to your plan. Anyone with it can access the conversation.</p>
                <button type="button" onClick={copyLink} className="rounded-md bg-teal-800 px-4 py-2 font-medium text-white">
                    Copy plan link
                </button>
                <p role="status">{copied ? 'Plan link copied.' : ''}</p>
                {manualLink && (
                    <label className="block text-sm font-medium">
                        Select and copy your plan link
                        <input readOnly value={manualLink} onFocus={event => event.target.select()}
                            className="mt-2 block w-full rounded-md border border-slate-400 p-2" />
                    </label>
                )}
            </section>
        </>
    );
}
