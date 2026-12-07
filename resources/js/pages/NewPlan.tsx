import { useRef, useState, type FormEvent } from 'react';

export default function NewPlan() {
    const [message, setMessage] = useState('');
    const [saving, setSaving] = useState(false);
    const [fieldError, setFieldError] = useState('');
    const [sendError, setSendError] = useState('');
    const textarea = useRef<HTMLTextAreaElement>(null);

    async function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        if (saving) return;
        setSaving(true);
        setFieldError('');
        setSendError('');
        try {
            const response = await fetch('/api/plans', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
                body: JSON.stringify({ openingMessage: message, startIntake: true }),
            });
            if (response.status === 422) {
                const { errors } = await response.json();
                setFieldError(errors.openingMessage);
                textarea.current?.focus();
            } else if (response.status === 201) {
                const { planUrl } = await response.json();
                window.location.assign(planUrl);
            } else {
                setSendError('Couldn’t save your plan. Try again.');
            }
        } catch {
            setSendError('Couldn’t save your plan. Try again.');
        } finally {
            setSaving(false);
        }
    }

    return (
        <main className="min-h-screen bg-slate-50 px-5 py-12 text-slate-900">
            <div className="mx-auto max-w-2xl">
                <h1 className="mb-6 text-4xl font-semibold tracking-tight">New plan</h1>
                <form onSubmit={submit} className="space-y-4 rounded-xl border border-slate-200 bg-white p-6">
                    <label htmlFor="goal" className="block text-lg font-semibold">What would you like to learn?</label>
                    <textarea
                        ref={textarea}
                        id="goal"
                        rows={4}
                        value={message}
                        readOnly={saving}
                        onChange={event => { setMessage(event.target.value); setFieldError(''); }}
                        aria-invalid={Boolean(fieldError)}
                        aria-describedby={fieldError ? 'goal-error' : undefined}
                        className="block w-full rounded-md border border-slate-400 p-3"
                    />
                    {fieldError && <p id="goal-error" role="alert" className="text-red-800">{fieldError}</p>}
                    {sendError && <p role="alert" className="text-red-800">{sendError}</p>}
                    <button disabled={saving} className="rounded-md bg-teal-800 px-4 py-2 font-medium text-white disabled:opacity-60">
                        {saving ? 'Saving…' : 'Start plan'}
                    </button>
                </form>
            </div>
        </main>
    );
}
