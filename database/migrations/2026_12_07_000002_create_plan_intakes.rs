use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE plan_intakes (
            plan_id BIGINT PRIMARY KEY REFERENCES plans(id),
            turn INTEGER NOT NULL DEFAULT 1 CHECK (turn > 0),
            attempt INTEGER NOT NULL DEFAULT 0 CHECK (attempt >= 0),
            status TEXT NOT NULL DEFAULT 'ready' CHECK (status IN ('ready', 'working', 'failed', 'question', 'draft')),
            claimed_until TIMESTAMPTZ,
            draft JSONB,
            CHECK ((status = 'working') = (claimed_until IS NOT NULL)),
            CHECK ((status = 'draft') = (draft IS NOT NULL))
        )"
    )
    .statement()
    .await?;

    db::query!(
        tx,
        "ALTER TABLE plan_profiles ADD COLUMN prior_skills_unknown BOOLEAN NOT NULL DEFAULT FALSE"
    )
    .statement()
    .await?;
    Ok(())
}
