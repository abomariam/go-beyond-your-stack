import { useEffect, useState } from 'react';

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
        <main className="mx-auto flex min-h-screen max-w-lg items-center px-6">
            <section className="w-full space-y-6 py-12">
                <h1 className="text-3xl font-semibold tracking-tight text-slate-900">Go Beyond Your Stack</h1>
                <div className="rounded-lg border border-slate-200 p-5">
                    <h2 className="font-medium text-slate-900">Database connection</h2>
                    <p className="mt-1 text-slate-600" role="status">
                        {statusLabels[status]}
                    </p>
                    <button
                        type="button"
                        className="mt-4 rounded-md bg-slate-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                        onClick={retry}
                        disabled={status === 'checking'}
                    >
                        Check again
                    </button>
                </div>
            </section>
        </main>
    );
}
