use laravel::{
    Error,
    db::{self, AnyTransaction},
};
use serde::{Deserialize, Serialize};

use crate::{
    openai::ResponseError,
    plans::{load_plan_messages, lock_plan},
};

use super::{IntakeDraft, Reply, ask};

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Action {
    Start { turn: i32 },
    Retry { turn: i32 },
    Answer { turn: i32, message: String },
}

impl Action {
    pub fn valid(&self) -> bool {
        match self {
            Self::Start { turn } | Self::Retry { turn } => *turn > 0,
            Self::Answer { turn, message } => *turn > 0 && !message.trim().is_empty() && !message.contains('\0'),
        }
    }
}

#[derive(Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Status {
    Ready,
    Working,
    Failed,
    Question,
    Draft,
}

#[derive(db::FromRow)]
struct IntakeRow {
    turn: i32,
    status: String,
    draft: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Intake {
    turn: i32,
    status: Status,
    draft: Option<IntakeDraft>,
}

impl IntakeRow {
    fn decode(self) -> laravel::Result<Intake> {
        let status = serde_json::from_value(serde_json::Value::String(self.status))
            .map_err(|_| Error::msg("Invalid stored intake status"))?;
        let draft = self
            .draft
            .as_deref()
            .map(serde_json::from_str)
            .transpose()
            .map_err(|_| Error::msg("Invalid stored intake draft"))?;
        Ok(Intake {
            turn: self.turn,
            status,
            draft,
        })
    }
}

pub(crate) async fn load(plan_id: i64) -> laravel::Result<Option<Intake>> {
    db::query!(
        "SELECT turn, CASE WHEN status = 'working' AND claimed_until <= clock_timestamp()
                      THEN 'failed' ELSE status END AS status, draft::text AS draft
         FROM plan_intakes WHERE plan_id = {plan_id}"
    )
    .select_as::<IntakeRow>()
    .await?
    .into_iter()
    .next()
    .map(IntakeRow::decode)
    .transpose()
}

pub(crate) async fn submit(plan_id: i64, action: Action) -> laravel::Result<bool> {
    let Some(attempt) = claim(plan_id, action).await? else {
        return Ok(false);
    };
    // The learner's message is committed before the call. No database lock is held during I/O.
    let reply = match ask(&load_plan_messages(plan_id).await?).await {
        Ok(reply) => Some(reply),
        Err(ResponseError::NotConfigured) => None,
        Err(error) => {
            tracing::warn!(reason = %error, "Chat intake did not receive a usable reply");
            None
        }
    };
    finish(plan_id, attempt, reply).await?;
    Ok(true)
}

async fn claim(plan_id: i64, action: Action) -> laravel::Result<Option<i32>> {
    db::transaction(async |tx| {
        lock_plan(tx, plan_id).await?;
        if has_confirmed_profile(tx, plan_id).await? {
            return Ok(None);
        }
        let (turn, expected_status, answer) = match action {
            Action::Start { turn } => (turn, "ready", None),
            Action::Retry { turn } => (turn, "failed", None),
            Action::Answer { turn, ref message } => (turn, "question", Some(message.trim())),
        };
        let new_turn = turn
            .checked_add(i32::from(answer.is_some()))
            .ok_or_else(|| Error::msg("Intake turn limit reached"))?;
        let attempt = db::query!(
            tx,
            "UPDATE plan_intakes SET turn = {new_turn}, attempt = attempt + 1, status = 'working',
                claimed_until = clock_timestamp() + INTERVAL '35 seconds'
             WHERE plan_id = {plan_id} AND turn = {turn}
                AND (status = {expected_status} OR
                    ({expected_status} = 'failed' AND status = 'working' AND claimed_until <= clock_timestamp()))
             RETURNING attempt"
        )
        .scalar::<i32>()
        .await?;
        if let (Some(_), Some(answer)) = (attempt, answer) {
            db::query!(
                tx,
                "INSERT INTO plan_messages (plan_id, role, body) VALUES ({plan_id}, 'learner', {answer})"
            )
            .insert()
            .await?;
        }
        Ok(attempt)
    })
    .await
}

async fn finish(plan_id: i64, attempt: i32, reply: Option<Reply>) -> laravel::Result<()> {
    let (status, body, draft) = match &reply {
        Some(Reply::Question(question)) => ("question", Some(question.as_str()), None),
        Some(Reply::Draft(draft)) => (
            "draft",
            Some("Your profile draft is ready to review."),
            Some(serde_json::to_string(draft).map_err(|_| Error::msg("Intake draft could not be encoded"))?),
        ),
        None => ("failed", None, None),
    };
    let draft = draft.as_deref();
    db::transaction(async |tx| {
        lock_plan(tx, plan_id).await?;
        if has_confirmed_profile(tx, plan_id).await? {
            return Ok(());
        }
        let applied = db::query!(
            tx,
            "UPDATE plan_intakes SET status = {status}, claimed_until = NULL, draft = CAST({draft} AS text)::jsonb
             WHERE plan_id = {plan_id} AND attempt = {attempt} AND status = 'working'
                AND claimed_until > clock_timestamp()
             RETURNING attempt"
        )
        .scalar::<i32>()
        .await?;
        if let (Some(_), Some(body)) = (applied, body) {
            db::query!(
                tx,
                "INSERT INTO plan_messages (plan_id, role, body) VALUES ({plan_id}, 'assistant', {body})"
            )
            .insert()
            .await?;
        }
        Ok(())
    })
    .await
}

async fn has_confirmed_profile(tx: &mut AnyTransaction<'_>, plan_id: i64) -> laravel::Result<bool> {
    Ok(db::query!(tx, "SELECT 1 FROM plan_profiles WHERE plan_id = {plan_id}")
        .scalar::<i32>()
        .await?
        .is_some())
}
