import AppHeader from '../AppHeader';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <>
            <AppHeader />
            <main className="app-page">
                <div className="surface-panel space-y-2">
                    <h1 className="page-title">{error.status}</h1>
                    <p className="text-muted">{error.message}</p>
                </div>
            </main>
        </>
    );
}
