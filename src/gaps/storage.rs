use laravel::{Error, db};
use serde::{Deserialize, Serialize};

use crate::{
    learning_paths::{self, Trigger},
    openai::ResponseError,
    plans::{PlanMessage, lock_plan},
    profiles::{load_profile, write_profile},
};

use super::{Analysis, Reply, ask};

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Action {
    Message { turn: i32, message: String },
    Retry { turn: i32 },
}

impl Action {
    pub fn valid(&self) -> bool {
        match self {
            Self::Message { turn, message } => *turn >= 0 && !message.trim().is_empty() && !message.contains('\0'),
            Self::Retry { turn } => *turn > 0,
        }
    }
}

#[derive(db::FromRow, Serialize)]
pub(crate) struct Chat {
    turn: i32,
    status: String,
}

#[derive(db::FromRow)]
struct AnalysisRow {
    profile_version: i32,
    revision: i32,
    result: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SavedAnalysis {
    profile_version: i32,
    revision: i32,
    #[serde(flatten)]
    result: Analysis,
}

#[derive(db::FromRow)]
struct Claim {
    first_message_id: i64,
    attempt: i32,
}

#[derive(db::FromRow)]
struct WorkspaceRow {
    profile_version: i32,
    analysis_version: Option<i32>,
    analysis_revision: Option<i32>,
    result: Option<String>,
    turn: Option<i32>,
    status: Option<String>,
    transcript: String,
}

pub(crate) struct Workspace {
    pub profile_version: i32,
    pub messages: Vec<PlanMessage>,
    pub chat: Option<Chat>,
    pub analysis: Option<SavedAnalysis>,
}

/// A poll must see the new assistant message and completed turn in the same snapshot.
pub(crate) async fn load_workspace(plan_id: i64) -> laravel::Result<Workspace> {
    let row = db::query!(
        "SELECT p.version AS profile_version, a.profile_version AS analysis_version, a.revision AS analysis_revision,
                a.result::text AS result,
                c.turn, CASE WHEN c.status = 'working' AND c.claimed_until <= clock_timestamp()
                   THEN 'failed' ELSE c.status END AS status,
                COALESCE((SELECT json_agg(json_build_object('role', m.role, 'body', m.body) ORDER BY m.id)::text
                   FROM plan_messages m WHERE m.plan_id = p.plan_id), '[]') AS transcript
         FROM plan_profiles p
         LEFT JOIN plan_gap_chats c ON c.plan_id = p.plan_id
         LEFT JOIN plan_gap_analyses a ON a.plan_id = p.plan_id
         WHERE p.plan_id = {plan_id}"
    )
    .select_as::<WorkspaceRow>()
    .await?
    .into_iter()
    .next()
    .ok_or_else(|| Error::msg("Confirmed profile no longer exists"))?;
    let messages = serde_json::from_str(&row.transcript).map_err(|_| Error::msg("Invalid stored gap transcript"))?;
    let chat = row.turn.zip(row.status).map(|(turn, status)| Chat { turn, status });
    let analysis = row
        .analysis_version
        .zip(row.analysis_revision)
        .zip(row.result)
        .map(|((version, revision), result)| decode_analysis(version, revision, &result))
        .transpose()?;
    Ok(Workspace {
        profile_version: row.profile_version,
        messages,
        chat,
        analysis,
    })
}

fn decode_analysis(profile_version: i32, revision: i32, result: &str) -> laravel::Result<SavedAnalysis> {
    let result = serde_json::from_str(result).map_err(|_| Error::msg("Invalid stored gap analysis"))?;
    Ok(SavedAnalysis {
        profile_version,
        revision,
        result,
    })
}

async fn load_analysis(plan_id: i64) -> laravel::Result<Option<SavedAnalysis>> {
    db::query!(
        "SELECT profile_version, revision, result::text AS result FROM plan_gap_analyses WHERE plan_id = {plan_id}"
    )
    .select_as::<AnalysisRow>()
    .await?
    .into_iter()
    .next()
    .map(|row| decode_analysis(row.profile_version, row.revision, &row.result))
    .transpose()
}

pub(crate) async fn submit(plan_id: i64, action: Action) -> laravel::Result<bool> {
    let Some(claim) = claim(plan_id, action).await? else {
        return Ok(false);
    };
    let profile = load_profile(plan_id)
        .await?
        .ok_or_else(|| Error::msg("Confirmed profile no longer exists"))?;
    let previous = load_analysis(plan_id).await?;
    let first_message_id = claim.first_message_id;
    let mut messages = db::query!(
        "SELECT role, body FROM plan_messages
         WHERE plan_id = {plan_id} AND id >= {first_message_id}
           AND id <= (SELECT max(id) FROM plan_messages WHERE plan_id = {plan_id} AND role = 'learner')
         ORDER BY id DESC LIMIT 24"
    )
    .select_as::<PlanMessage>()
    .await?;
    messages.reverse();
    let has_saved_path = db::query!("SELECT 1 FROM plan_learning_paths WHERE plan_id = {plan_id} AND status = 'ready'")
        .scalar::<i32>()
        .await?
        .is_some();
    let reply = match ask(&profile, previous.as_ref(), has_saved_path, &messages).await {
        Ok(reply) => Some(reply),
        Err(ResponseError::NotConfigured) => None,
        Err(error) => {
            tracing::warn!(reason = %error, "Gap chat did not receive a usable reply");
            None
        }
    };
    if let Some(followup) = finish(plan_id, claim.attempt, profile.version, reply).await? {
        let generated = learning_paths::generate(plan_id, Trigger::Automatic).await?;
        if !generated
            && (followup.analysis_changed || followup.revise_path)
            && let Some(message) = messages.last()
        {
            learning_paths::revision::propose(plan_id, &message.body, claim.attempt, followup.revise_path).await?;
        }
    }
    Ok(true)
}

async fn claim(plan_id: i64, action: Action) -> laravel::Result<Option<Claim>> {
    db::transaction(async |tx| {
        lock_plan(tx, plan_id).await?;
        let confirmed = db::query!(tx, "SELECT version FROM plan_profiles WHERE plan_id = {plan_id}")
            .scalar::<i32>()
            .await?
            .is_some();
        if !confirmed {
            return Ok(None);
        }
        let (turn, message) = match &action {
            Action::Message { turn, message } => (*turn, Some(message.trim())),
            Action::Retry { turn } => (*turn, None),
        };
        let new_message = message.is_some();
        let new_turn = turn
            .checked_add(i32::from(new_message))
            .ok_or_else(|| Error::msg("Gap chat turn limit reached"))?;
        // Only the first message creates the chat row. The parent lock also covers concurrent
        // starts from two tabs and all later attempts on this plan.
        if turn == 0 {
            let exists = db::query!(tx, "SELECT turn FROM plan_gap_chats WHERE plan_id = {plan_id}")
                .scalar::<i32>()
                .await?
                .is_some();
            if exists {
                return Ok(None);
            }
            let message = message.ok_or_else(|| Error::msg("Missing first gap chat message"))?;
            let first_message_id = db::query!(
                tx,
                "INSERT INTO plan_messages (plan_id, role, body) VALUES ({plan_id}, 'learner', {message}) RETURNING id"
            )
            .insert_returning_id()
            .await?
            .ok_or_else(|| Error::msg("Gap message insert returned no ID"))?;
            db::query!(
                tx,
                "INSERT INTO plan_gap_chats (plan_id, first_message_id, turn, attempt, status, claimed_until)
                 VALUES ({plan_id}, {first_message_id}, 1, 1, 'working', clock_timestamp() + INTERVAL '35 seconds')"
            )
            .insert()
            .await?;
            return Ok(Some(Claim {
                first_message_id,
                attempt: 1,
            }));
        }
        let claim = db::query!(
            tx,
            "UPDATE plan_gap_chats SET turn = {new_turn}, attempt = attempt + 1, status = 'working',
                 claimed_until = clock_timestamp() + INTERVAL '35 seconds'
             WHERE plan_id = {plan_id} AND turn = {turn}
               AND (status = 'failed' OR (status = 'idle' AND {new_message})
                    OR (status = 'working' AND claimed_until <= clock_timestamp()))
             RETURNING first_message_id, attempt"
        )
        .select_as::<Claim>()
        .await?
        .into_iter()
        .next();
        if let (Some(_), Some(message)) = (&claim, message) {
            db::query!(
                tx,
                "INSERT INTO plan_messages (plan_id, role, body) VALUES ({plan_id}, 'learner', {message})"
            )
            .insert()
            .await?;
        }
        Ok(claim)
    })
    .await
}

struct FollowUp {
    analysis_changed: bool,
    revise_path: bool,
}

async fn finish(
    plan_id: i64,
    attempt: i32,
    source_version: i32,
    reply: Option<Reply>,
) -> laravel::Result<Option<FollowUp>> {
    db::transaction(async |tx| {
        lock_plan(tx, plan_id).await?;
        let latest_version = db::query!(tx, "SELECT version FROM plan_profiles WHERE plan_id = {plan_id}")
            .scalar::<i32>().await?;
        let reply = reply.filter(|_| latest_version == Some(source_version));
        let status = if reply.is_some() { "idle" } else { "failed" };
        let applied = db::query!(
            tx,
            "UPDATE plan_gap_chats SET status = {status}, claimed_until = NULL
             WHERE plan_id = {plan_id} AND attempt = {attempt} AND status = 'working'
                  AND claimed_until > clock_timestamp()
             RETURNING attempt"
        ).scalar::<i32>().await?.is_some();
        let Some(reply) = reply.filter(|_| applied) else {
            return Ok(None);
        };
        let mut version = source_version;
        if let Some((edit, prior_unknown)) = reply.edit {
            version = write_profile(tx, plan_id, Some(version), &edit, prior_unknown).await?
                .ok_or_else(|| Error::msg("Profile changed during gap analysis"))?;
        }
        let mut analysis_changed = false;
        if let Some(analysis) = reply.analysis {
            let json = serde_json::to_string(&analysis).map_err(|_| Error::msg("Gap analysis could not be encoded"))?;
            analysis_changed = db::query!(
                tx,
                "INSERT INTO plan_gap_analyses AS current (plan_id, profile_version, result)
                 VALUES ({plan_id}, {version}, CAST({json} AS text)::jsonb)
                 ON CONFLICT (plan_id) DO UPDATE SET profile_version = EXCLUDED.profile_version,
                    result = EXCLUDED.result, revision = current.revision + 1
                 WHERE current.profile_version <> EXCLUDED.profile_version OR current.result IS DISTINCT FROM EXCLUDED.result
                 RETURNING revision"
            ).scalar::<i32>().await?.is_some();
        }
        let body = &reply.message;
        db::query!(tx, "INSERT INTO plan_messages (plan_id, role, body) VALUES ({plan_id}, 'assistant', {body})")
            .insert().await?;
        Ok(Some(FollowUp {analysis_changed, revise_path: reply.revise_path}))
    }).await
}
