use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE plan_chat (
            plan_id BIGINT PRIMARY KEY REFERENCES plans(id),
            turn INTEGER NOT NULL DEFAULT 1 CHECK (turn > 0),
            attempt BIGINT NOT NULL DEFAULT 0 CHECK (attempt >= 0),
            status TEXT NOT NULL DEFAULT 'ready' CHECK (status IN ('ready', 'working', 'idle', 'failed')),
            claimed_until TIMESTAMPTZ,
            committed_result JSONB,
            CHECK ((status = 'working') = (claimed_until IS NOT NULL))
        )"
    )
    .statement()
    .await?;
    Ok(())
}
