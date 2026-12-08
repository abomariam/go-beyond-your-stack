use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE plan_gap_analyses (
            plan_id BIGINT PRIMARY KEY REFERENCES plan_profiles(plan_id),
            profile_version INTEGER NOT NULL CHECK (profile_version > 0),
            revision INTEGER NOT NULL DEFAULT 1 CHECK (revision > 0),
            result JSONB NOT NULL
        )"
    )
    .statement()
    .await?;
    Ok(())
}
