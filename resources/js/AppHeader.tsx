export default function AppHeader({ atHome = false, showNewPlan = false }: { atHome?: boolean; showNewPlan?: boolean }) {
    return (
        <header className="app-header">
            <div className="app-frame flex min-h-16 items-center justify-between gap-3">
                <a href="/" className="flex min-w-0 items-center gap-2.5 py-2 font-semibold">
                    <span aria-hidden="true" className="grid size-9 shrink-0 place-items-center rounded-control bg-brand text-lg text-on-brand">✦</span>
                    <span className="wrap-anywhere">Go Beyond Your Stack</span>
                </a>
                {!atHome && (
                    <nav aria-label="Plans" className="flex shrink-0 items-center gap-2 whitespace-nowrap sm:gap-4">
                        <a href="/" className="text-link py-3 text-sm">Your goals</a>
                        {showNewPlan && <a href="/plans/new" className="button-secondary px-3 sm:px-4">New plan</a>}
                    </nav>
                )}
            </div>
        </header>
    );
}
