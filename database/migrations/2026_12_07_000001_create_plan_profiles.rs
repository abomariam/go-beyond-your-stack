use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE plan_profiles (
            plan_id BIGINT PRIMARY KEY REFERENCES plans(id),
            goal TEXT NOT NULL CHECK (goal ~ '[^[:space:]]'),
            experience TEXT,
            prior_skills_unknown BOOLEAN NOT NULL,
            version INTEGER NOT NULL CHECK (version > 0)
        )"
    )
    .statement()
    .await?;

    db::query!(
        tx,
        "CREATE TABLE plan_profile_skills (
            plan_id BIGINT NOT NULL REFERENCES plan_profiles(plan_id) ON DELETE CASCADE,
            position INTEGER NOT NULL CHECK (position >= 0),
            catalog_id BIGINT,
            name TEXT NOT NULL CHECK (name ~ '[^[:space:]]'),
            level TEXT NOT NULL CHECK (level IN ('beginner', 'intermediate', 'advanced')),
            PRIMARY KEY (plan_id, position)
        )"
    )
    .statement()
    .await?;
    Ok(())
}
