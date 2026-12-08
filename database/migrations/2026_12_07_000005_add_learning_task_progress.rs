use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE plan_learning_tasks ADD COLUMN status TEXT NOT NULL DEFAULT 'remaining'
         CHECK (status IN ('remaining', 'completed', 'already_known'))"
    )
    .statement()
    .await?;
    Ok(())
}
