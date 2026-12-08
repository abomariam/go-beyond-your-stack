import { useEffect, useState } from 'react';
import AppHeader from '../AppHeader';

const statusLabels = {
    checking: 'Checking the connection…',
    ready: 'Connected',
    unavailable: 'Unavailable',
};

type ConnectionStatus = keyof typeof statusLabels;

export default function Welcome() {
    const [status, setStatus] = useState<ConnectionStatus>('checking');
    const [attempt, setAttempt] = useState(0);

    useEffect(() => {
        const controller = new AbortController();

        async function checkConnection() {
            try {
                const response = await fetch('/api/readyz', { signal: controller.signal });
                if (!controller.signal.aborted) {
                    setStatus(response.ok ? 'ready' : 'unavailable');
                }
            } catch {
                if (!controller.signal.aborted) {
                    setStatus('unavailable');
                }
            }
        }

        void checkConnection();
        return () => controller.abort();
    }, [attempt]);

    function retry() {
        setStatus('checking');
        setAttempt(previous => previous + 1);
    }

    return (
        <>
            <AppHeader />
            <main className="app-page space-y-6">
                <h1 className="page-title">Setup</h1>
                <section className="surface-panel">
                    <h2 className="section-title">Database connection</h2>
                    <p className="mt-1 text-muted" role="status">
                        {statusLabels[status]}
                    </p>
                    <button
                        type="button"
                        className="button-primary mt-4"
                        onClick={retry}
                        disabled={status === 'checking'}
                    >
                        Check again
                    </button>
                </section>
            </main>
        </>
    );
}
