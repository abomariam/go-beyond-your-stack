use laravel::{
    Error,
    db::{self, AnyTransaction},
};
use serde::{Deserialize, Serialize};

use crate::{
    gaps::Analysis,
    learning_paths::{self, LearningPath, Task},
    plans::{PlanMessage, load_plan_messages, lock_plan, touch},
    profiles::{ProfileInput, SavedProfile, load_profile, write_profile},
};

use super::ToolResult;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Action {
    Start { turn: i32 },
    Message { turn: i32, message: String },
    Retry { turn: i32 },
}

impl Action {
    pub(crate) fn valid(&self) -> bool {
        match self {
            Self::Start { turn } | Self::Retry { turn } => *turn > 0,
            Self::Message { turn, message } => *turn > 0 && !message.trim().is_empty() && !message.contains('\0'),
        }
    }
}

#[derive(db::FromRow)]
struct Turn {
    turn: i32,
    status: String,
    committed: Option<String>,
}

#[derive(Serialize)]
struct Chat {
    turn: i32,
    status: String,
}

pub(super) struct Claim {
    pub plan_id: i64,
    attempt: i64,
    pub committed: Option<ToolResult>,
}

#[derive(Serialize)]
pub(crate) struct Workspace {
    version: String,
    chat: Chat,
    messages: Vec<PlanMessage>,
    profile: Option<SavedProfile>,
    path: Option<LearningPath>,
}

pub(super) struct PlanContext {
    pub profile: Option<SavedProfile>,
    pub analysis: Option<Analysis>,
    pub path: Option<LearningPath>,
}

async fn load_context(tx: &mut AnyTransaction<'_>, plan_id: i64) -> laravel::Result<PlanContext> {
    let analysis = db::query!(
        tx,
        "SELECT result::text FROM plan_gap_analyses WHERE plan_id = {plan_id}"
    )
    .scalar::<String>()
    .await?
    .map(|result| serde_json::from_str(&result).map_err(|_| Error::msg("Invalid saved analysis")))
    .transpose()?;
    Ok(PlanContext {
        analysis,
        profile: load_profile(tx, plan_id).await?,
        path: learning_paths::load(tx, plan_id).await?,
    })
}

async fn turn(tx: &mut AnyTransaction<'_>, plan_id: i64) -> laravel::Result<Turn> {
    db::query!(
        tx,
        "SELECT turn, committed_result::text AS committed,
        CASE WHEN status = 'working' AND claimed_until <= clock_timestamp() THEN 'failed' ELSE status END AS status
        FROM plan_chat WHERE plan_id = {plan_id}"
    )
    .select_as::<Turn>()
    .await?
    .into_iter()
    .next()
    .ok_or_else(|| Error::msg("Chat state no longer exists"))
}

pub(crate) async fn workspace(plan_id: i64) -> laravel::Result<Workspace> {
    db::transaction(async |tx| {
        lock_plan(tx, plan_id).await?;
        let state = turn(tx, plan_id).await?;
        let version = db::query!(tx, "SELECT snapshot_version FROM plans WHERE id = {plan_id}")
            .scalar::<i64>()
            .await?
            .ok_or_else(|| Error::msg("Plan no longer exists"))?;
        let messages = load_plan_messages(tx, plan_id).await?;
        Ok(Workspace {
            version: version.to_string(),
            chat: Chat {
                turn: state.turn,
                status: state.status,
            },
            messages,
            profile: load_profile(tx, plan_id).await?,
            path: learning_paths::load(tx, plan_id).await?,
        })
    })
    .await
}

pub(super) async fn claim(plan_id: i64, action: Action) -> laravel::Result<Option<Claim>> {
    db::transaction(async |tx| {
        lock_plan(tx, plan_id).await?;
        let current = turn(tx, plan_id).await?;
        let (requested_turn, expected_status, message) = match &action {
            Action::Start { turn } => (*turn, "ready", None),
            Action::Message { turn, message } => (*turn, "idle", Some(message.trim())),
            Action::Retry { turn } => (*turn, "failed", None),
        };
        if current.turn != requested_turn || current.status != expected_status {
            return Ok(None);
        }
        let committed = if matches!(action, Action::Retry { .. }) {
            current
                .committed
                .as_deref()
                .map(serde_json::from_str::<ToolResult>)
                .transpose()
                .map_err(|_| Error::msg("Invalid saved tool result"))?
        } else {
            None
        };
        if let Some(message) = message {
            db::query!(
                tx,
                "INSERT INTO plan_messages (plan_id, role, body) VALUES ({plan_id}, 'learner', {message})"
            )
            .insert()
            .await?;
        }
        let advance = i32::from(message.is_some());
        let clear_result = !matches!(action, Action::Retry { .. });
        let attempt = db::query!(
            tx,
            "UPDATE plan_chat SET status = 'working', attempt = attempt + 1,
            turn = turn + {advance}, claimed_until = clock_timestamp() + INTERVAL '95 seconds',
            committed_result = CASE WHEN {clear_result} THEN NULL ELSE committed_result END
            WHERE plan_id = {plan_id} RETURNING attempt"
        )
        .scalar::<i64>()
        .await?
        .ok_or_else(|| Error::msg("Chat claim was not saved"))?;
        touch(tx, plan_id).await?;
        Ok(Some(Claim {
            plan_id,
            attempt,
            committed,
        }))
    })
    .await
}

impl Claim {
    async fn active(&self, tx: &mut AnyTransaction<'_>) -> laravel::Result<bool> {
        let plan_id = self.plan_id;
        let attempt = self.attempt;
        Ok(db::query!(
            tx,
            "SELECT attempt FROM plan_chat WHERE plan_id = {plan_id}
            AND status = 'working' AND attempt = {attempt} AND claimed_until > clock_timestamp()"
        )
        .scalar::<i64>()
        .await?
        .is_some())
    }

    pub async fn context(&self) -> laravel::Result<(PlanContext, Vec<PlanMessage>)> {
        let plan_id = self.plan_id;
        db::transaction(async |tx| {
            lock_plan(tx, plan_id).await?;
            let context = load_context(tx, plan_id).await?;
            let mut messages = db::query!(
                tx,
                "SELECT role, body FROM plan_messages
                WHERE plan_id = {plan_id} ORDER BY id DESC LIMIT 24"
            )
            .select_as::<PlanMessage>()
            .await?;
            messages.reverse();
            Ok((context, messages))
        })
        .await
    }

    pub async fn finish(&self, reply: Option<&str>) -> laravel::Result<()> {
        let plan_id = self.plan_id;
        db::transaction(async |tx| {
            lock_plan(tx, plan_id).await?;
            if !self.active(tx).await? {
                return Ok(());
            }
            let status = if let Some(reply) = reply {
                db::query!(
                    tx,
                    "INSERT INTO plan_messages (plan_id, role, body) VALUES ({plan_id}, 'assistant', {reply})"
                )
                .insert()
                .await?;
                "idle"
            } else {
                "failed"
            };
            db::query!(
                tx,
                "UPDATE plan_chat SET status = {status}, claimed_until = NULL WHERE plan_id = {plan_id}"
            )
            .update()
            .await?;
            touch(tx, plan_id).await
        })
        .await
    }

    pub async fn commit(
        &self,
        source: &PlanContext,
        edit: Option<(ProfileInput, bool)>,
        analysis: Analysis,
        tasks: Vec<Task>,
        pace: Option<i32>,
    ) -> laravel::Result<ToolResult> {
        let plan_id = self.plan_id;
        db::transaction(async |tx| {
            lock_plan(tx, plan_id).await?;
            let current = turn(tx, plan_id).await?;
            if !self.active(tx).await? || current.committed.is_some() {
                return Err(Error::msg("This turn no longer owns the plan update"));
            }
            let expected_path = source.path.as_ref().map(|path| (path.revision, path.progress_version));
            let actual_path = learning_paths::load(tx, plan_id).await?.map(|path| (path.revision, path.progress_version));
            if actual_path != expected_path {
                return Err(Error::msg("The path or progress changed during planning"));
            }
            let expected_profile = source.profile.as_ref().map(|profile| profile.version);
            let (profile_version, profile_changed) = if let Some((profile, prior_unknown)) = edit {
                let version = write_profile(tx, plan_id, expected_profile, &profile, prior_unknown).await?
                    .ok_or_else(|| Error::msg("The profile changed during planning"))?;
                (version, true)
            } else {
                (expected_profile.ok_or_else(|| Error::msg("A saved profile is required"))?, false)
            };
            let result = serde_json::to_string(&analysis).map_err(|_| Error::msg("Invalid gap analysis"))?;
            let analysis_revision = db::query!(tx, "INSERT INTO plan_gap_analyses AS a (plan_id, profile_version, result)
                VALUES ({plan_id}, {profile_version}, CAST({result} AS text)::jsonb)
                ON CONFLICT (plan_id) DO UPDATE SET profile_version = EXCLUDED.profile_version, result = EXCLUDED.result,
                    revision = a.revision + CASE WHEN a.profile_version <> EXCLUDED.profile_version
                        OR a.result <> EXCLUDED.result THEN 1 ELSE 0 END
                RETURNING revision").scalar::<i32>().await?.ok_or_else(|| Error::msg("Analysis was not saved"))?;
            let path = learning_paths::persist(tx, plan_id, profile_version, analysis_revision, &analysis.goal, pace, tasks).await?;
            let outcome = ToolResult { revision: path.revision, profile_changed };
            let encoded = serde_json::to_string(&outcome).map_err(|_| Error::msg("Invalid tool result"))?;
            db::query!(tx, "UPDATE plan_chat SET committed_result = CAST({encoded} AS text)::jsonb WHERE plan_id = {plan_id}")
                .update().await?;
            touch(tx, plan_id).await?;
            Ok(outcome)
        }).await
    }
}
