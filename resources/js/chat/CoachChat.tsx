import { useCallback, useEffect, useRef, useState, type FormEvent } from 'react';
import { fetchCurrentPlan, submitChat, type ChatAction, type PlanMessage, type SavedPlanData } from './api';

interface CoachChatProps {
    planId: string;
    data: SavedPlanData;
    onUpdate: (data: SavedPlanData) => void;
}

function ReplyText({ body }: { body: string }) {
    const [visibleText, setVisibleText] = useState('');

    useEffect(() => {
        const motion = window.matchMedia('(prefers-reduced-motion: reduce)');
        const characters = Array.from(body);
        const step = Math.max(3, Math.ceil(characters.length / 64));
        let end = 0;
        let timer: ReturnType<typeof setTimeout>;

        function reveal() {
            end = motion.matches ? characters.length : end + step;
            setVisibleText(characters.slice(0, end).join(''));
            if (end < characters.length) timer = setTimeout(reveal, 24);
        }

        reveal();
        return () => clearTimeout(timer);
    }, [body]);

    return <><span className="sr-only">{body}</span><span aria-hidden="true">{visibleText}</span></>;
}

function MessageBubble({ message, animate = false }: { message: PlanMessage; animate?: boolean }) {
    const learner = message.role === 'learner';
    return (
        <li className={`flex flex-col gap-1 ${learner ? 'items-end' : 'items-start'}`}>
            <span className="px-1 text-xs font-semibold text-muted">{learner ? 'You' : 'Assistant'}</span>
            <p className={`min-w-0 max-w-[92%] rounded-2xl px-3.5 py-2.5 text-sm leading-relaxed whitespace-pre-wrap [overflow-wrap:anywhere] ${learner
                ? 'rounded-br-sm bg-brand text-on-brand'
                : 'rounded-bl-sm border border-line bg-surface text-ink'}`}>
                {animate ? <ReplyText body={message.body} /> : message.body}
            </p>
        </li>
    );
}

export default function CoachChat({ planId, data, onUpdate }: CoachChatProps) {
    const [answer, setAnswer] = useState('');
    const [sending, setSending] = useState(false);
    const [error, setError] = useState('');
    const [outgoing, setOutgoing] = useState<{ body: string; index: number } | null>(null);
    const [restoredCount] = useState(data.messages.length);
    const viewport = useRef<HTMLDivElement>(null);
    const chatContent = useRef<HTMLDivElement>(null);
    const followTail = useRef(true);
    const request = useRef<AbortController | null>(null);
    const automaticStart = useRef(false);
    const { turn, status } = data.chat;
    const waiting = sending || status === 'working';
    const savedOutgoing = outgoing && data.messages.slice(outgoing.index)
        .some(message => message.role === 'learner' && message.body === outgoing.body);

    useEffect(() => () => request.current?.abort(), []);

    useEffect(() => {
        const log = viewport.current;
        const content = chatContent.current;
        if (!log || !content) return;

        const observer = new ResizeObserver(() => {
            if (followTail.current) log.scrollTop = log.scrollHeight;
        });
        observer.observe(log);
        observer.observe(content);
        return () => observer.disconnect();
    }, []);

    const send = useCallback(async (action: ChatAction) => {
        if (request.current) return;
        const controller = new AbortController();
        request.current = controller;
        setSending(true);
        setError('');
        try {
            const response = await submitChat(planId, action, controller.signal);
            if (!response.ok && response.status !== 409) throw new Error('Chat request failed');
            const saved = await response.json() as SavedPlanData;
            if (controller.signal.aborted) return;
            onUpdate(saved);
            if ('message' in action) {
                const lastLearner = saved.messages.findLast(message => message.role === 'learner');
                const savedTurn = saved.chat.turn;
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
                setOutgoing(null);
            }
        }
    }, [planId, onUpdate]);

    const refresh = useCallback(async (signal: AbortSignal) => {
        const response = await fetchCurrentPlan(planId, signal);
        if (!response.ok) throw new Error('Could not load conversation');
        const saved = await response.json() as SavedPlanData;
        if (!signal.aborted) {
            onUpdate(saved);
            const lastLearner = saved.messages.findLast(message => message.role === 'learner');
            const savedTurn = saved.chat.turn;
            if (savedTurn > turn && lastLearner?.body === answer.trim()) {
                setAnswer('');
            }
            setError('');
        }
    }, [answer, planId, turn, onUpdate]);

    useEffect(() => {
        if (status === 'ready' && !automaticStart.current) {
            automaticStart.current = true;
            void send({ action: 'start', turn });
        }
    }, [status, turn, send]);

    useEffect(() => {
        if (!waiting) return;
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
    }, [refresh, waiting]);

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
        if (!message || status !== 'idle' || waiting || request.current) return;
        followTail.current = true;
        if (viewport.current) viewport.current.scrollTop = viewport.current.scrollHeight;
        setOutgoing({ body: message, index: data.messages.length });
        void send({ action: 'message', turn, message });
    }

    return (
        <section className="coach-panel flex min-w-0 flex-col rounded-panel border border-line bg-surface shadow-panel" aria-labelledby="conversation">
            <header className="shrink-0 border-b border-line px-4 py-3 sm:px-5">
                <h2 id="conversation" tabIndex={-1} className="section-title">Conversation</h2>
            </header>
            <div ref={viewport} tabIndex={0} role="region" aria-label="Conversation messages"
                className="min-h-0 flex-1 overflow-y-auto overscroll-contain bg-canvas px-4 py-4 [overflow-anchor:none]"
                onScroll={event => {
                    const log = event.currentTarget;
                    followTail.current = log.scrollHeight - log.scrollTop - log.clientHeight < 32;
                }}>
                <div ref={chatContent} className="space-y-4">
                    <ol aria-live="polite" aria-relevant="additions" className="space-y-4">
                        {data.messages.map((message, index) => (
                            <MessageBubble key={index} message={message}
                                animate={message.role === 'assistant' && index >= restoredCount} />
                        ))}
                        {outgoing && !savedOutgoing && (
                            <MessageBubble key="outgoing" message={{ role: 'learner', body: outgoing.body }} />
                        )}
                    </ol>
                    {waiting && <div role="status" className="flex flex-col items-start gap-1">
                        <span className="px-1 text-xs font-semibold text-muted">Assistant<span className="sr-only"> is typing</span></span>
                        <span className="flex items-center gap-1 rounded-2xl rounded-bl-sm border border-line bg-surface px-4 py-3.5 text-brand" aria-hidden="true">
                            <span className="coach-typing-dot" />
                            <span className="coach-typing-dot" />
                            <span className="coach-typing-dot" />
                        </span>
                    </div>}
                    {error && (
                        <div className="space-y-2">
                            <p role="alert" className="text-danger">{error}</p>
                            <button type="button" className="text-link" disabled={sending} onClick={() => void checkConversation()}>Check conversation</button>
                        </div>
                    )}
                    {status === 'failed' && !sending && (
                        <div className="space-y-2">
                            <p role="alert" className="text-danger">The assistant couldn’t respond. Your message is saved, and you can retry it.</p>
                            {data.path && (
                                <p className="text-sm text-muted">You can still work through your saved exercises.</p>
                            )}
                            <button type="button" className="text-link" onClick={() => void send({ action: 'retry', turn })}>Retry assistant</button>
                        </div>
                    )}
                    {status === 'ready' && automaticStart.current && !waiting && (
                        <button type="button" className="text-link" onClick={() => void send({ action: 'start', turn })}>Retry assistant</button>
                    )}
                </div>
            </div>
            {(status === 'idle' || outgoing) && (
                <form className="shrink-0 space-y-2 border-t border-line px-4 py-3 sm:px-5" onSubmit={sendMessage}>
                    <label htmlFor="chat-reply" className="block text-sm font-medium">Message the assistant</label>
                    <div className="flex items-end gap-2">
                        <textarea id="chat-reply" rows={2} value={outgoing ? '' : answer} readOnly={waiting}
                            onChange={event => setAnswer(event.target.value)}
                            placeholder="Ask about skills, exercises, or pacing"
                            className="form-control max-h-28 min-w-0 resize-y text-sm" />
                        <button disabled={waiting || !answer.trim()} className="button-primary shrink-0"
                            aria-label="Send message">Send</button>
                    </div>
                </form>
            )}
        </section>
    );
}
