use laravel::{Error, db};
use rand::SeedableRng;
use rand::distr::{Alphanumeric, SampleString};
use rand::rngs::{StdRng, SysRng};
use sha2::{Digest, Sha256};

const TOKEN_LENGTH: usize = 43;

#[derive(db::FromRow, serde::Serialize)]
pub struct PlanMessage {
    pub role: String,
    pub body: String,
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
        Ok(())
    })
    .await?;

    Ok(token)
}

/// Return the transcript in insertion order, or None for an invalid or unissued token.
pub async fn load_messages(token: &str) -> laravel::Result<Option<Vec<PlanMessage>>> {
    let Some(plan_id) = resolve_plan_id(token).await? else {
        return Ok(None);
    };
    Ok(Some(load_plan_messages(plan_id).await?))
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

pub(crate) async fn load_plan_messages(plan_id: i64) -> laravel::Result<Vec<PlanMessage>> {
    db::query!("SELECT role, body FROM plan_messages WHERE plan_id = {plan_id} ORDER BY id ASC")
        .select_as::<PlanMessage>()
        .await
}
