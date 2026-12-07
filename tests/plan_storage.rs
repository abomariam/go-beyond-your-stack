use app::plans::{create_plan, load_messages};
use laravel::{db, testing::prelude::*};
use sha2::{Digest, Sha256};

#[laravel::test]
async fn plans_store_only_digests_and_load_their_own_ordered_messages(app: Application) -> laravel::Result<()> {
    let fastapi = create_plan("Learn FastAPI").await?;
    let cli = create_plan("Build a CLI").await?;
    assert!(fastapi != cli);

    let digests = db::query!("SELECT token_digest FROM plans")
        .select_as::<String>()
        .await?;
    assert_eq!(digests.len(), 2);
    for token in [&fastapi, &cli] {
        assert_eq!(token.len(), 43);
        assert!(token.bytes().all(|byte| byte.is_ascii_alphanumeric()));
        assert!(digests.contains(&hex::encode(Sha256::digest(token.as_bytes()))));
    }
    app.assert_database_count("plan_messages", 2).await;

    let fastapi_digest = hex::encode(Sha256::digest(fastapi.as_bytes()));
    db::query!(
        "INSERT INTO plan_messages (plan_id, role, body)
         SELECT id, 'learner', 'Add a book endpoint' FROM plans WHERE token_digest = {fastapi_digest}"
    )
    .insert()
    .await?;

    for (token, expected) in [
        (&fastapi, vec!["Learn FastAPI", "Add a book endpoint"]),
        (&cli, vec!["Build a CLI"]),
    ] {
        let messages = load_messages(token).await?.expect("issued token should resolve");
        assert!(messages.iter().all(|message| message.role == "learner"));
        let bodies: Vec<_> = messages.iter().map(|message| message.body.as_str()).collect();
        assert_eq!(bodies, expected);
    }
    Ok(())
}

#[laravel::test]
async fn invalid_and_unissued_tokens_resolve_to_no_plan(_app: Application) -> laravel::Result<()> {
    let unknown = laravel::str::random(43);
    for token in ["", "short", &"!".repeat(43), &unknown] {
        assert!(load_messages(token).await?.is_none());
    }
    Ok(())
}

#[laravel::test]
async fn a_failed_opening_message_rolls_back_the_plan_insert(app: Application) -> laravel::Result<()> {
    let existing = create_plan("Learn FastAPI").await?;
    assert!(create_plan("Invalid\0message").await.is_err());
    app.assert_database_count("plans", 1).await;
    app.assert_database_count("plan_messages", 1).await;
    assert!(load_messages(&existing).await?.is_some());
    Ok(())
}
