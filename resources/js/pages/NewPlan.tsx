import { useRef, useState, type FormEvent } from 'react';
import AppHeader from '../AppHeader';
import { rememberGoal } from '../goalHistory';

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
                const { planUrl }: { planUrl: string } = await response.json();
                rememberGoal(planUrl, message.trim());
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
        <>
            <AppHeader />
            <main className="app-page">
                <h1 className="page-title mb-6">New plan</h1>
                <form onSubmit={submit} className="surface-panel space-y-4">
                    <label htmlFor="goal" className="section-title block">What would you like to learn?</label>
                    <textarea
                        ref={textarea}
                        id="goal"
                        rows={4}
                        value={message}
                        readOnly={saving}
                        onChange={event => { setMessage(event.target.value); setFieldError(''); }}
                        aria-invalid={Boolean(fieldError)}
                        aria-describedby={fieldError ? 'goal-error' : undefined}
                        className="form-control"
                    />
                    {fieldError && <p id="goal-error" role="alert" className="text-danger">{fieldError}</p>}
                    {sendError && <p role="alert" className="text-danger">{sendError}</p>}
                    <button disabled={saving} className="button-primary">
                        {saving ? 'Saving…' : 'Start plan'}
                    </button>
                </form>
            </main>
        </>
    );
}
