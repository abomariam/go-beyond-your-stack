import { assistantReply, learnerMessage } from './sample';

interface SampleChatProps {
    revealed: boolean;
    onSelectGoal: () => void;
}

export default function SampleChat({ revealed, onSelectGoal }: SampleChatProps) {
    return (
        <section aria-labelledby="chat-title" className="rounded-xl border border-slate-200 bg-white p-6 sm:p-8">
            <h2 id="chat-title" className="text-xl font-semibold text-slate-950">
                Goal conversation
            </h2>
            <p className="mt-1 text-sm text-slate-600">Scripted example</p>
            <div aria-live="polite">
                {revealed ? (
                    <dl className="mt-6 space-y-5">
                        <div className="rounded-lg bg-slate-100 p-4">
                            <dt className="text-sm font-semibold text-slate-900">Learner</dt>
                            <dd className="mt-1 leading-relaxed text-slate-700">{learnerMessage}</dd>
                        </div>
                        <div className="rounded-lg bg-teal-50 p-4">
                            <dt className="text-sm font-semibold text-teal-900">Assistant</dt>
                            <dd className="mt-1 leading-relaxed text-slate-700">{assistantReply}</dd>
                        </div>
                    </dl>
                ) : (
                    <button
                        type="button"
                        onClick={onSelectGoal}
                        className="mt-6 rounded-lg bg-teal-800 px-4 py-3 text-left font-medium text-white hover:bg-teal-900 focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-teal-800"
                    >
                        Try the FastAPI book API goal
                    </button>
                )}
            </div>
            {revealed && (
                <a
                    href="#path-title"
                    className="mt-4 inline-block text-sm font-medium text-teal-800 underline md:hidden"
                >
                    Go to learning path
                </a>
            )}
        </section>
    );
}
