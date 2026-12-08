import { useCallback, useEffect, useRef, useState, type FormEvent } from 'react';
import { fetchCurrentPlan, submitChat, type ChatAction, type SavedPlanData } from './api';

interface IntakeChatProps {
    token: string;
    data: SavedPlanData;
    manual: boolean;
    onUpdate: (data: SavedPlanData) => void;
    onManual: (manual: boolean) => void;
}

const linkClass = 'font-medium text-teal-800 underline disabled:opacity-60';

export default function IntakeChat({ token, data, manual, onUpdate, onManual }: IntakeChatProps) {
    const [answer, setAnswer] = useState('');
    const [sending, setSending] = useState(false);
    const [error, setError] = useState('');
    const request = useRef<AbortController | null>(null);
    const automaticStart = useRef(false);
    const confirmed = data.profile !== null;
    const turn = confirmed ? data.chat?.turn ?? 0 : data.intake?.turn;
    const status = confirmed ? data.chat?.status ?? 'idle' : data.intake?.status;
    const waiting = status !== undefined && (sending || status === 'working');
    const serverWorking = status === 'working' || data.path?.status === 'working' || data.revision?.status === 'working';
    const shouldPoll = confirmed ? serverWorking || sending : serverWorking && !sending;

    useEffect(() => () => request.current?.abort(), []);

    const send = useCallback(async (action: ChatAction) => {
        if (request.current) return;
        const controller = new AbortController();
        request.current = controller;
        setSending(true);
        setError('');
        try {
            const response = await submitChat(token, confirmed, action, controller.signal);
            if (!response.ok && response.status !== 409) throw new Error('Intake request failed');
            const saved = await response.json() as SavedPlanData;
            if (controller.signal.aborted) return;
            onUpdate(saved);
            if ('message' in action) {
                const lastLearner = saved.messages.findLast(message => message.role === 'learner');
                const savedTurn = saved.chat?.turn ?? saved.intake?.turn ?? 0;
                if (response.ok || (savedTurn > action.turn && lastLearner?.body === action.message)) {
                    setAnswer('');
                } else {
                    setError('The conversation changed. Review the latest messages before sending.');
                }
            }
        } catch {
            if (!controller.signal.aborted) setError('Couldn’t reach chat. Check the conversation before trying again.');
        } finally {
            if (!controller.signal.aborted) {
                request.current = null;
                setSending(false);
            }
        }
    }, [confirmed, token, onUpdate]);

    const refresh = useCallback(async (signal: AbortSignal) => {
        const response = await fetchCurrentPlan(token, signal);
        if (!response.ok) throw new Error('Could not load conversation');
        const saved = await response.json() as SavedPlanData;
        if (!signal.aborted) {
            onUpdate(saved);
            const lastLearner = saved.messages.findLast(message => message.role === 'learner');
            const savedTurn = saved.chat?.turn ?? saved.intake?.turn ?? 0;
            if (turn !== undefined && savedTurn > turn && lastLearner?.body === answer.trim()) {
                setAnswer('');
            }
            setError('');
        }
    }, [answer, token, turn, onUpdate]);

    useEffect(() => {
        if (status === 'ready' && turn !== undefined && !automaticStart.current) {
            automaticStart.current = true;
            void send({ action: 'start', turn });
        }
    }, [status, turn, send]);

    useEffect(() => {
        if (!shouldPoll) return;
        const controller = new AbortController();
        let timer: ReturnType<typeof setTimeout>;
        async function poll() {
            try {
                await refresh(controller.signal);
            } catch {
                if (!controller.signal.aborted) setError('Couldn’t check for an assistant reply.');
            }
            if (!controller.signal.aborted) timer = setTimeout(() => void poll(), 1200);
        }
        timer = setTimeout(() => void poll(), 1200);
        return () => {
            controller.abort();
            clearTimeout(timer);
        };
    }, [refresh, shouldPoll]);

    async function checkConversation() {
        if (request.current) return;
        const controller = new AbortController();
        request.current = controller;
        setSending(true);
        try {
            await refresh(controller.signal);
        } catch {
            if (!controller.signal.aborted) setError('Couldn’t check the conversation. Try again.');
        } finally {
            if (!controller.signal.aborted) {
                request.current = null;
                setSending(false);
            }
        }
    }

    function sendMessage(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        const message = answer.trim();
        if (!message || turn === undefined || waiting) return;
        void send({ action: confirmed ? 'message' : 'answer', turn, message });
    }

    return (
        <section className="space-y-4 rounded-xl border border-slate-200 bg-white p-6" aria-labelledby="conversation">
            <h2 id="conversation" className="text-xl font-semibold">Conversation</h2>
            <ol className="space-y-4" aria-live="polite">
                {data.messages.map((message, index) => (
                    <li key={index}>
                        <span className="text-sm font-semibold text-teal-800">
                            {message.role === 'learner' ? 'Learner' : 'Assistant'}
                        </span>
                        <p className="mt-1 whitespace-pre-wrap break-words">{message.body}</p>
                    </li>
                ))}
            </ol>
            {waiting && <p role="status" className="text-slate-700">Waiting for the assistant…</p>}
            {status && error && (
                <div className="space-y-2">
                    <p role="alert" className="text-red-800">{error}</p>
                    <button type="button" className={linkClass} disabled={sending} onClick={() => void checkConversation()}>Check conversation</button>
                </div>
            )}
            {status === 'failed' && turn !== undefined && !sending && (
                <div className="space-y-2">
                    <p role="alert" className="text-red-800">The assistant couldn’t respond. Your message is saved, and you can retry it.</p>
                    {data.path?.status === 'ready' && !data.path.readOnly && (
                        <p className="text-sm text-slate-700">You can still work through your saved exercises.</p>
                    )}
                    <button type="button" className={linkClass} onClick={() => void send({ action: 'retry', turn })}>Retry assistant</button>
                </div>
            )}
            {status === 'ready' && turn !== undefined && !waiting && !error && (
                <button type="button" className={linkClass} onClick={() => void send({ action: 'start', turn })}>Start assistant</button>
            )}
            {(status === 'question' || confirmed) && (
                <form className="space-y-2" onSubmit={sendMessage}>
                    <label htmlFor="chat-reply" className="block font-medium">{confirmed ? 'Message the assistant' : 'Reply to the assistant'}</label>
                    <textarea id="chat-reply" rows={3} value={answer} readOnly={waiting}
                        onChange={event => setAnswer(event.target.value)}
                        className="block w-full rounded-md border border-slate-400 p-2" />
                    <button disabled={waiting || !answer.trim()} className="rounded-md bg-teal-800 px-4 py-2 font-medium text-white disabled:opacity-60">{confirmed ? 'Send message' : 'Send reply'}</button>
                    <p className="text-sm text-slate-600">{confirmed
                        ? 'Ask about your goal, update your skills, or change your exercises or pace.'
                        : 'You can ask to continue with what you’ve shared.'}</p>
                </form>
            )}
            {!confirmed && status && status !== 'draft' && !manual && (
                <button type="button" className={linkClass} onClick={() => onManual(true)}>Enter profile manually</button>
            )}
            {status === 'draft' && manual && (
                <button type="button" className={linkClass} onClick={() => onManual(false)}>Replace manual draft with assistant draft</button>
            )}
        </section>
    );
}
