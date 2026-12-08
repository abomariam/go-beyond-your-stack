use laravel::{Error, db};
use rand::SeedableRng;
use rand::distr::{Alphanumeric, SampleString};
use rand::rngs::{StdRng, SysRng};
use sha2::{Digest, Sha256};

const TOKEN_LENGTH: usize = 43;

#[derive(db::FromRow, serde::Deserialize, serde::Serialize)]
pub struct PlanMessage {
    pub role: String,
    pub body: String,
}

#[derive(db::FromRow, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GoalDetails {
    title: String,
    created_at: i64,
}

pub(crate) async fn load_goal_details(tx: &mut db::AnyTransaction<'_>, plan_id: i64) -> laravel::Result<GoalDetails> {
    db::query!(
        tx,
        "SELECT COALESCE(profile.goal, (
                    SELECT body FROM plan_messages WHERE plan_id = p.id ORDER BY id LIMIT 1
                )) AS title,
                CAST(EXTRACT(EPOCH FROM p.created_at) * 1000 AS BIGINT) AS created_at
         FROM plans p
         LEFT JOIN plan_profiles profile ON profile.plan_id = p.id
         WHERE p.id = {plan_id}"
    )
    .select_as::<GoalDetails>()
    .await?
    .into_iter()
    .next()
    .ok_or_else(|| Error::msg("Plan no longer exists"))
}

fn token_digest(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

/// Return the bearer token once the plan and its opening learner message are committed.
pub async fn create_plan(opening_message: &str) -> laravel::Result<String> {
    let mut rng = StdRng::try_from_rng(&mut SysRng).map_err(|_| Error::msg("Plan token generation failed"))?;
    let token = Alphanumeric.sample_string(&mut rng, TOKEN_LENGTH);
    let digest = token_digest(&token);

    db::transaction(async |tx| {
        let plan_id = db::query!(tx, "INSERT INTO plans (token_digest) VALUES ({digest}) RETURNING id")
            .insert_returning_id()
            .await?
            .ok_or_else(|| Error::msg("Plan insert returned no ID"))?;
        db::query!(
            tx,
            "INSERT INTO plan_messages (plan_id, role, body) VALUES ({plan_id}, 'learner', {opening_message})"
        )
        .insert()
        .await?;
        db::query!(tx, "INSERT INTO plan_chat (plan_id) VALUES ({plan_id})")
            .insert()
            .await?;
        Ok(())
    })
    .await?;

    Ok(token)
}

pub(crate) async fn lock_plan(tx: &mut db::AnyTransaction<'_>, plan_id: i64) -> laravel::Result<()> {
    db::query!(tx, "SELECT id FROM plans WHERE id = {plan_id} FOR UPDATE")
        .scalar::<i64>()
        .await?
        .ok_or_else(|| Error::msg("Plan no longer exists"))?;
    Ok(())
}

pub(crate) async fn touch(tx: &mut db::AnyTransaction<'_>, plan_id: i64) -> laravel::Result<()> {
    db::query!(
        tx,
        "UPDATE plans SET snapshot_version = snapshot_version + 1 WHERE id = {plan_id}"
    )
    .update()
    .await?;
    Ok(())
}

/// Return the transcript in insertion order, or None for an invalid or unissued token.
pub async fn load_messages(token: &str) -> laravel::Result<Option<Vec<PlanMessage>>> {
    let Some(plan_id) = resolve_plan_id(token).await? else {
        return Ok(None);
    };
    db::transaction(async |tx| Ok(Some(load_plan_messages(tx, plan_id).await?))).await
}

pub async fn resolve_plan_id(token: &str) -> laravel::Result<Option<i64>> {
    if token.len() != TOKEN_LENGTH || !token.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return Ok(None);
    }

    let digest = token_digest(token);
    db::query!("SELECT id FROM plans WHERE token_digest = {digest}")
        .scalar::<i64>()
        .await
}

pub(crate) async fn load_plan_messages(
    tx: &mut db::AnyTransaction<'_>,
    plan_id: i64,
) -> laravel::Result<Vec<PlanMessage>> {
    db::query!(
        tx,
        "SELECT role, body FROM plan_messages WHERE plan_id = {plan_id} ORDER BY id ASC"
    )
    .select_as::<PlanMessage>()
    .await
}
