use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE plan_gap_chats (
            plan_id BIGINT PRIMARY KEY REFERENCES plan_profiles(plan_id),
            first_message_id BIGINT NOT NULL REFERENCES plan_messages(id),
            turn INTEGER NOT NULL CHECK (turn > 0),
            attempt INTEGER NOT NULL CHECK (attempt > 0),
            status TEXT NOT NULL CHECK (status IN ('working', 'idle', 'failed')),
            claimed_until TIMESTAMPTZ,
            CHECK ((status = 'working') = (claimed_until IS NOT NULL))
        )"
    )
    .statement()
    .await?;
    db::query!(
        tx,
        "CREATE TABLE plan_gap_analyses (
            plan_id BIGINT PRIMARY KEY REFERENCES plan_profiles(plan_id),
            profile_version INTEGER NOT NULL CHECK (profile_version > 0),
            result JSONB NOT NULL
        )"
    )
    .statement()
    .await?;
    Ok(())
}
