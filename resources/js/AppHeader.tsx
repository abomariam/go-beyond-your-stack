export default function AppHeader({ atHome = false }: { atHome?: boolean }) {
    return (
        <header className="app-header">
            <div className="app-frame flex min-h-16 items-center justify-between gap-3">
                <a href="/" className="flex items-center gap-2.5 py-2 font-semibold">
                    <span aria-hidden="true" className="grid size-9 shrink-0 place-items-center rounded-control bg-brand text-lg text-on-brand">✦</span>
                    <span>Go Beyond Your Stack</span>
                </a>
                {!atHome && <a href="/" className="text-link shrink-0 py-3 text-sm">Your goals</a>}
            </div>
        </header>
    );
}
