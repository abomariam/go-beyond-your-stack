use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "ALTER TABLE plans DROP COLUMN token_digest")
        .statement()
        .await?;
    Ok(())
}
