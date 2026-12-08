use laravel::{
    Error,
    db::{self, AnyTransaction},
};
use serde::{Deserialize, Serialize};

use crate::{gaps::Analysis, openai::ResponseError, plans::lock_plan, profiles::load_profile};

use super::super::storage::{self, LearningPath};
use super::{Preview, draft};

#[derive(db::FromRow)]
struct Anchor {
    profile_version: i32,
    analysis_revision: i32,
    path_revision: i32,
    progress_version: i32,
    outdated: bool,
    analysis: String,
}

#[derive(db::FromRow)]
struct ProposalRow {
    id: i64,
    request: String,
    state: String,
    profile_version: i32,
    analysis_revision: i32,
    path_revision: i32,
    progress_version: i32,
    preview: Option<String>,
}

impl ProposalRow {
    fn matches(&self, anchor: &Anchor) -> bool {
        self.profile_version == anchor.profile_version
            && self.analysis_revision == anchor.analysis_revision
            && self.path_revision == anchor.path_revision
            && self.progress_version == anchor.progress_version
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProposalView {
    id: String,
    status: String,
    request: String,
    preview: Option<Preview>,
}

#[derive(db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CompletedWork {
    id: String,
    action: String,
    finish_condition: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Decision {
    Accept,
    Decline,
}

pub(crate) enum DecisionResult {
    Saved,
    Conflict,
    Missing,
}

enum Start<'a> {
    Chat {
        request: &'a str,
        attempt: i32,
        explicit: bool,
    },
    Retry {
        id: i64,
    },
}

pub(crate) async fn propose(plan_id: i64, request: &str, attempt: i32, explicit: bool) -> laravel::Result<()> {
    generate(
        plan_id,
        Start::Chat {
            request,
            attempt,
            explicit,
        },
    )
    .await?;
    Ok(())
}

pub(crate) async fn retry(plan_id: i64, id: i64) -> laravel::Result<bool> {
    generate(plan_id, Start::Retry { id }).await
}

async fn generate(plan_id: i64, start: Start<'_>) -> laravel::Result<bool> {
    let Some((proposal_id, request, anchor)) = claim(plan_id, start).await? else {
        return Ok(false);
    };
    let analysis: Analysis =
        serde_json::from_str(&anchor.analysis).map_err(|_| Error::msg("Invalid analysis for revision"))?;
    let previous = storage::load(plan_id)
        .await?
        .ok_or_else(|| Error::msg("Saved path no longer exists"))?;
    let profile = load_profile(plan_id)
        .await?
        .ok_or_else(|| Error::msg("Confirmed profile no longer exists"))?;
    let preview = if profile.version == anchor.profile_version && previous.revision == anchor.path_revision {
        match draft(&request, &profile, &analysis, previous).await {
            Ok(preview) => Some(preview),
            Err(ResponseError::NotConfigured) => None,
            Err(error) => {
                tracing::warn!(reason = %error, "Path revision did not receive a usable reply");
                None
            }
        }
    } else {
        None
    };
    publish(plan_id, proposal_id, preview).await?;
    Ok(true)
}

async fn anchor(tx: &mut AnyTransaction<'_>, plan_id: i64) -> laravel::Result<Option<Anchor>> {
    Ok(db::query!(
        tx,
        "SELECT p.version AS profile_version, a.revision AS analysis_revision, path.revision AS path_revision,
                path.progress_version, (path.profile_version <> p.version OR path.analysis_revision <> a.revision) AS outdated,
                a.result::text AS analysis
         FROM plan_learning_paths path
         JOIN plan_gap_analyses a ON a.plan_id = path.plan_id
         JOIN plan_profiles p ON p.plan_id = path.plan_id AND a.profile_version = p.version
         WHERE path.plan_id = {plan_id} AND path.status = 'ready'"
    ).select_as::<Anchor>().await?.into_iter().next())
}

async fn proposal(tx: &mut AnyTransaction<'_>, plan_id: i64) -> laravel::Result<Option<ProposalRow>> {
    Ok(db::query!(
        tx,
        "SELECT id, request, profile_version, analysis_revision, path_revision, progress_version, preview::text AS preview,
                CASE WHEN state = 'working' AND claimed_until <= clock_timestamp() THEN 'failed' ELSE state END AS state
         FROM plan_path_proposals WHERE plan_id = {plan_id}"
    ).select_as::<ProposalRow>().await?.into_iter().next())
}

async fn claim(plan_id: i64, start: Start<'_>) -> laravel::Result<Option<(i64, String, Anchor)>> {
    db::transaction(async |tx| {
        lock_plan(tx, plan_id).await?;
        let Some(current) = anchor(tx, plan_id).await? else { return Ok(None); };
        let existing = proposal(tx, plan_id).await?;
        let request = match start {
            Start::Chat { request, attempt, explicit } => {
                if !explicit && !current.outdated {
                    return Ok(None);
                }
                let latest = db::query!(tx, "SELECT attempt FROM plan_gap_chats WHERE plan_id = {plan_id}")
                    .scalar::<i32>().await?;
                if latest != Some(attempt) || existing.as_ref().is_some_and(|p| p.state == "working" && p.matches(&current)) {
                    return Ok(None);
                }
                request.to_owned()
            }
            Start::Retry { id } => {
                let Some(existing) = existing.filter(|p| p.id == id) else { return Ok(None); };
                if !matches!(existing.state.as_str(), "failed" | "stale")
                    && !(matches!(existing.state.as_str(), "working" | "ready") && !existing.matches(&current))
                {
                    return Ok(None);
                }
                existing.request
            }
        };
        let (profile_version, analysis_revision, path_revision, progress_version) =
            (current.profile_version, current.analysis_revision, current.path_revision, current.progress_version);
        let id = db::query!(
            tx,
            "INSERT INTO plan_path_proposals
                (plan_id, request, state, claimed_until, profile_version, analysis_revision, path_revision, progress_version)
             VALUES ({plan_id}, {request}, 'working', clock_timestamp() + INTERVAL '35 seconds', {profile_version},
                     {analysis_revision}, {path_revision}, {progress_version})
             ON CONFLICT (plan_id) DO UPDATE SET id = EXCLUDED.id, request = EXCLUDED.request,
                state = EXCLUDED.state, claimed_until = EXCLUDED.claimed_until,
                profile_version = EXCLUDED.profile_version, analysis_revision = EXCLUDED.analysis_revision,
                path_revision = EXCLUDED.path_revision, progress_version = EXCLUDED.progress_version, preview = NULL
             RETURNING id"
        ).insert_returning_id().await?.ok_or_else(|| Error::msg("Revision claim returned no ID"))?;
        Ok(Some((id, request, current)))
    }).await
}

async fn publish(plan_id: i64, id: i64, preview: Option<Preview>) -> laravel::Result<()> {
    db::transaction(async |tx| {
        lock_plan(tx, plan_id).await?;
        let Some(proposal) = proposal(tx, plan_id).await?.filter(|p| p.id == id && p.state == "working") else { return Ok(()); };
        let matching = anchor(tx, plan_id).await?.as_ref().is_some_and(|current| proposal.matches(current));
        let (state, encoded) = match (matching, preview) {
            (true, Some(preview)) => ("ready", Some(serde_json::to_string(&preview).map_err(|_| Error::msg("Revision preview could not be encoded"))?)),
            (true, None) => ("failed", None),
            (false, _) => ("stale", None),
        };
        db::query!(
            tx,
            "UPDATE plan_path_proposals SET state = {state}, claimed_until = NULL, preview = CAST({encoded} AS text)::jsonb
             WHERE plan_id = {plan_id} AND id = {id} AND claimed_until > clock_timestamp()"
        ).update().await?;
        Ok(())
    }).await
}

pub(crate) async fn decide(plan_id: i64, id: i64, decision: Decision) -> laravel::Result<DecisionResult> {
    db::transaction(async |tx| {
        lock_plan(tx, plan_id).await?;
        let Some(proposal) = proposal(tx, plan_id).await?.filter(|p| p.id == id) else {
            return Ok(DecisionResult::Missing);
        };
        let state = match decision {
            Decision::Accept => "accepted",
            Decision::Decline => "declined",
        };
        if proposal.state == state {
            return Ok(DecisionResult::Saved);
        }
        if proposal.state != "ready" {
            return Ok(DecisionResult::Conflict);
        }
        let message = match decision {
            Decision::Accept => {
                let Some(current) = anchor(tx, plan_id).await?.filter(|current| proposal.matches(current)) else {
                    return Ok(DecisionResult::Conflict);
                };
                let preview = decode(
                    proposal
                        .preview
                        .as_deref()
                        .ok_or_else(|| Error::msg("Revision preview is missing"))?,
                )?;
                accept(tx, plan_id, current, preview).await?;
                "Revision accepted. Your updated learning path is ready."
            }
            Decision::Decline => "Revision declined. The saved exercises are still available.",
        };
        db::query!(
            tx,
            "UPDATE plan_path_proposals SET state = {state}, preview = NULL WHERE plan_id = {plan_id} AND id = {id}"
        )
        .update()
        .await?;
        db::query!(
            tx,
            "INSERT INTO plan_messages (plan_id, role, body) VALUES ({plan_id}, 'assistant', {message})"
        )
        .insert()
        .await?;
        Ok(DecisionResult::Saved)
    })
    .await
}

async fn accept(tx: &mut AnyTransaction<'_>, plan_id: i64, anchor: Anchor, preview: Preview) -> laravel::Result<()> {
    let old_revision = anchor.path_revision;
    let revision = old_revision
        .checked_add(1)
        .ok_or_else(|| Error::msg("Path revision limit reached"))?;
    let mut previous = preview.previous;
    previous.read_only = true;
    previous.next_task_id = None;
    let snapshot = serde_json::to_string(&previous).map_err(|_| Error::msg("Path history could not be encoded"))?;
    db::query!(
        tx,
        "INSERT INTO plan_learning_history (plan_id, revision, snapshot)
         VALUES ({plan_id}, {old_revision}, CAST({snapshot} AS text)::jsonb)"
    )
    .insert()
    .await?;
    db::query!(tx, "DELETE FROM plan_learning_prerequisites WHERE plan_id = {plan_id}")
        .delete()
        .await?;
    db::query!(
        tx,
        "UPDATE plan_learning_tasks SET retired_in_revision = {revision}
         WHERE plan_id = {plan_id} AND retired_in_revision IS NULL"
    )
    .update()
    .await?;
    storage::persist_tasks(tx, plan_id, preview.tasks).await?;
    let analysis_revision = anchor.analysis_revision;
    let profile_version = anchor.profile_version;
    let goal = preview.goal;
    let pace_minutes = preview.pace_minutes;
    db::query!(
        tx,
        "UPDATE plan_learning_paths SET revision = {revision}, analysis_revision = {analysis_revision},
            profile_version = {profile_version}, goal = {goal}, pace_minutes = {pace_minutes}, progress_version = 0
         WHERE plan_id = {plan_id}"
    )
    .update()
    .await?;
    Ok(())
}

fn decode(data: &str) -> laravel::Result<Preview> {
    serde_json::from_str(data).map_err(|_| Error::msg("Invalid revision preview"))
}

pub(crate) async fn load(plan_id: i64) -> laravel::Result<Option<ProposalView>> {
    #[derive(db::FromRow)]
    struct View {
        id: String,
        status: String,
        request: String,
        preview: Option<String>,
    }
    db::query!(
        "SELECT r.id::text AS id, r.request, r.preview::text AS preview,
            CASE WHEN r.state = 'working' AND r.claimed_until <= clock_timestamp() THEN 'failed'
                 WHEN r.state IN ('ready', 'working') AND (
                    r.profile_version <> p.version OR r.analysis_revision <> a.revision
                    OR r.path_revision <> path.revision OR r.progress_version <> path.progress_version)
                    THEN 'stale'
                 ELSE r.state END AS status
         FROM plan_path_proposals r
         JOIN plan_learning_paths path ON path.plan_id = r.plan_id
         JOIN plan_profiles p ON p.plan_id = r.plan_id
         JOIN plan_gap_analyses a ON a.plan_id = r.plan_id
         WHERE r.plan_id = {plan_id}"
    )
    .select_as::<View>()
    .await?
    .into_iter()
    .next()
    .map(|row| {
        let preview = row.preview.as_deref().map(decode).transpose()?;
        Ok(ProposalView {
            id: row.id,
            status: row.status,
            request: row.request,
            preview,
        })
    })
    .transpose()
}

pub(crate) async fn history(plan_id: i64) -> laravel::Result<Vec<LearningPath>> {
    #[derive(db::FromRow)]
    struct Row {
        snapshot: String,
    }
    db::query!(
        "SELECT snapshot::text AS snapshot FROM plan_learning_history WHERE plan_id = {plan_id} ORDER BY revision DESC"
    )
    .select_as::<Row>()
    .await?
    .into_iter()
    .map(|row| serde_json::from_str(&row.snapshot).map_err(|_| Error::msg("Invalid learning path history")))
    .collect()
}

pub(crate) async fn carried_completed(plan_id: i64) -> laravel::Result<Vec<CompletedWork>> {
    db::query!(
        "SELECT id::text AS id, action, finish_condition FROM plan_learning_tasks
         WHERE plan_id = {plan_id} AND retired_in_revision IS NOT NULL AND status = 'completed'
         ORDER BY retired_in_revision, position, id"
    )
    .select_as::<CompletedWork>()
    .await
}
