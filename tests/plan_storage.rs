use app::plans::create_plan;
use laravel::{db, testing::prelude::*};

#[laravel::test]
async fn a_failed_opening_message_rolls_back_the_plan_insert(app: Application) -> laravel::Result<()> {
    let existing = create_plan("Learn FastAPI").await?;
    assert!(create_plan("Invalid\0message").await.is_err());
    app.assert_database_count("plans", 1).await;
    app.assert_database_count("plan_messages", 1).await;
    let surviving_id = db::query!("SELECT id FROM plans").scalar::<i64>().await?;
    assert_eq!(surviving_id, Some(existing));
    Ok(())
}
