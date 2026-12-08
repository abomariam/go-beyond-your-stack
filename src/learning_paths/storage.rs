use std::collections::{HashMap, HashSet};

use laravel::{
    Error,
    db::{self, AnyTransaction},
};
use serde::{Deserialize, Serialize};

use crate::{gaps::Analysis, openai::ResponseError, plans::lock_plan};

use super::{
    Task, draft,
    progress::{Progress, TaskStatus},
};

#[derive(Clone, Copy)]
pub(crate) enum Trigger {
    Automatic,
    Retry,
}

#[derive(db::FromRow)]
struct Source {
    profile_version: i32,
    revision: i32,
    result: String,
}

struct Claim {
    analysis: Analysis,
    attempt: i32,
    revision: i32,
    profile_version: i32,
}

#[derive(db::FromRow)]
struct PathRow {
    status: String,
    revision: i32,
    pace_minutes: Option<i32>,
    analysis_revision: i32,
    profile_version: i32,
    goal: String,
    read_only: bool,
    tasks: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LearningPath {
    pub(super) status: String,
    pub(super) revision: i32,
    pub(super) pace_minutes: Option<i32>,
    analysis_revision: i32,
    profile_version: i32,
    pub(super) goal: String,
    pub(super) read_only: bool,
    pub(super) tasks: Vec<SavedTask>,
    pub(super) next_task_id: Option<String>,
    progress: Progress,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PathSummary {
    status: String,
    read_only: bool,
    progress: Progress,
    remaining_minutes: i64,
    next_task: Option<String>,
}

impl LearningPath {
    pub(crate) fn into_summary(self) -> PathSummary {
        let remaining_minutes = self
            .tasks
            .iter()
            .filter(|task| task.status == TaskStatus::Remaining)
            .map(|task| i64::from(task.estimated_minutes))
            .sum();
        let next_task = self.next_task_id.and_then(|id| {
            self.tasks
                .into_iter()
                .find(|task| task.id == id)
                .map(|task| task.action)
        });
        PathSummary {
            status: self.status,
            read_only: self.read_only,
            progress: self.progress,
            remaining_minutes,
            next_task,
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SavedTask {
    pub(super) id: String,
    pub(super) gap_id: String,
    pub(super) gap_skill: String,
    pub(super) action: String,
    pub(super) finish_condition: String,
    pub(super) estimated_minutes: i32,
    pub(super) prerequisite_ids: Vec<String>,
    pub(super) status: TaskStatus,
    #[serde(default)]
    pub(super) unmet_prerequisite_ids: Vec<String>,
}

pub(crate) async fn load(plan_id: i64) -> laravel::Result<Option<LearningPath>> {
    db::query!(
        "SELECT CASE WHEN p.status = 'working' AND p.claimed_until <= clock_timestamp()
                    THEN 'failed' ELSE p.status END AS status,
                p.revision, p.pace_minutes, p.analysis_revision, p.profile_version, p.goal,
                (p.analysis_revision <> a.revision OR p.profile_version <> profile.version) AS read_only,
                COALESCE((SELECT json_agg(json_build_object(
                    'id', t.id::text, 'gapId', t.gap_id, 'gapSkill', t.gap_skill,
                    'action', t.action, 'finishCondition', t.finish_condition,
                    'estimatedMinutes', t.estimated_minutes, 'status', t.status,
                    'prerequisiteIds', COALESCE((
                       SELECT json_agg(parent.id::text ORDER BY parent.position)
                       FROM plan_learning_prerequisites r
                       JOIN plan_learning_tasks parent ON parent.plan_id = r.plan_id AND parent.id = r.prerequisite_id
                       WHERE r.plan_id = t.plan_id AND r.task_id = t.id), '[]'::json)
                ) ORDER BY t.position)::text FROM plan_learning_tasks t WHERE t.plan_id = p.plan_id AND t.retired_in_revision IS NULL), '[]') AS tasks
         FROM plan_learning_paths p
         JOIN plan_gap_analyses a ON a.plan_id = p.plan_id
         JOIN plan_profiles profile ON profile.plan_id = p.plan_id
         WHERE p.plan_id = {plan_id}"
    )
    .select_as::<PathRow>()
    .await?
    .into_iter()
    .next()
    .map(|row| {
        let mut tasks: Vec<SavedTask> =
            serde_json::from_str(&row.tasks).map_err(|_| Error::msg("Invalid saved exercises"))?;
        let fulfilled: HashSet<_> = tasks
            .iter()
            .filter(|task| task.status != TaskStatus::Remaining)
            .map(|task| task.id.clone())
            .collect();
        let mut progress = Progress::default();
        let mut next_task_id = None;
        for task in &mut tasks {
            progress.record(task.status);
            task.unmet_prerequisite_ids = task
                .prerequisite_ids
                .iter()
                .filter(|id| !fulfilled.contains(*id))
                .cloned()
                .collect();
            if !row.read_only
                && next_task_id.is_none()
                && task.status == TaskStatus::Remaining
                && task.unmet_prerequisite_ids.is_empty()
            {
                next_task_id = Some(task.id.clone());
            }
        }
        Ok(LearningPath {
            status: row.status,
            revision: row.revision,
            pace_minutes: row.pace_minutes,
            analysis_revision: row.analysis_revision,
            profile_version: row.profile_version,
            goal: row.goal,
            read_only: row.read_only,
            tasks,
            next_task_id,
            progress,
        })
    })
    .transpose()
}

pub(crate) async fn generate(plan_id: i64, trigger: Trigger) -> laravel::Result<bool> {
    let Some(claim) = claim(plan_id, trigger).await? else {
        return Ok(false);
    };
    let gaps = claim.analysis.practice_gaps();
    let tasks = match draft(&claim.analysis.goal, &gaps).await {
        Ok(tasks) => Some(tasks),
        Err(ResponseError::NotConfigured) => None,
        Err(error) => {
            tracing::warn!(reason = %error, "Learning path generation did not receive a usable reply");
            None
        }
    };
    finish(plan_id, claim, tasks).await?;
    Ok(true)
}

async fn claim(plan_id: i64, trigger: Trigger) -> laravel::Result<Option<Claim>> {
    db::transaction(async |tx| {
        lock_plan(tx, plan_id).await?;
        let source = db::query!(
            tx,
            "SELECT a.profile_version, a.revision, a.result::text AS result
             FROM plan_gap_analyses a
             JOIN plan_profiles p ON p.plan_id = a.plan_id AND p.version = a.profile_version
             WHERE a.plan_id = {plan_id}"
        ).select_as::<Source>().await?.into_iter().next();
        let Some(source) = source else {
            return Ok(None);
        };
        let analysis: Analysis = serde_json::from_str(&source.result).map_err(|_| Error::msg("Invalid stored gap analysis"))?;
        let (revision, profile_version) = (source.revision, source.profile_version);
        let goal = &analysis.goal;
        let retry = matches!(trigger, Trigger::Retry);
        let attempt = db::query!(
            tx,
            "INSERT INTO plan_learning_paths AS path
                (plan_id, analysis_revision, profile_version, goal, status, attempt, claimed_until)
             VALUES ({plan_id}, {revision}, {profile_version}, {goal}, 'working', 1, clock_timestamp() + INTERVAL '35 seconds')
             ON CONFLICT (plan_id) DO UPDATE
                 SET analysis_revision = EXCLUDED.analysis_revision, profile_version = EXCLUDED.profile_version,
                     goal = EXCLUDED.goal, status = 'working', attempt = path.attempt + 1,
                     claimed_until = EXCLUDED.claimed_until
             WHERE path.status <> 'ready' AND (
                 path.analysis_revision <> EXCLUDED.analysis_revision
                 OR ({retry} AND (path.status = 'failed' OR path.claimed_until <= clock_timestamp()))
             )
             RETURNING attempt"
        ).scalar::<i32>().await?;
        Ok(attempt.map(|attempt| Claim {analysis, attempt, revision, profile_version}))
    }).await
}

async fn finish(plan_id: i64, claim: Claim, tasks: Option<Vec<Task>>) -> laravel::Result<()> {
    db::transaction(async |tx| {
        lock_plan(tx, plan_id).await?;
        let revision = claim.revision;
        let profile_version = claim.profile_version;
        let attempt = claim.attempt;
        let current = db::query!(
            tx,
            "SELECT a.revision FROM plan_gap_analyses a
             JOIN plan_profiles p ON p.plan_id = a.plan_id AND p.version = a.profile_version
             WHERE a.plan_id = {plan_id} AND a.revision = {revision} AND a.profile_version = {profile_version}"
        )
        .scalar::<i32>()
        .await?
        .is_some();
        let tasks = tasks.filter(|_| current);
        let status = if tasks.is_some() { "ready" } else { "failed" };
        let updated = db::query!(
            tx,
            "UPDATE plan_learning_paths SET status = {status}, claimed_until = NULL
             WHERE plan_id = {plan_id} AND attempt = {attempt} AND status = 'working'
                 AND claimed_until > clock_timestamp()
             RETURNING attempt"
        )
        .scalar::<i32>()
        .await?
        .is_some();
        let Some(tasks) = tasks.filter(|_| updated) else {
            return Ok(());
        };
        persist_tasks(tx, plan_id, tasks).await
    })
    .await
}

pub(super) async fn persist_tasks(tx: &mut AnyTransaction<'_>, plan_id: i64, tasks: Vec<Task>) -> laravel::Result<()> {
    let mut saved: HashMap<String, i64> = HashMap::new();
    for (index, task) in tasks.into_iter().enumerate() {
        let position = i32::try_from(index).map_err(|_| Error::msg("Too many learning tasks"))?;
        let Task {
            key,
            gap_id,
            gap_skill,
            action,
            finish_condition,
            estimated_minutes,
            prerequisite_keys,
            retained_task_id,
        } = task;
        let id = if let Some(retained) = retained_task_id {
            let id = retained.parse::<i64>().map_err(|_| Error::msg("Invalid retained task ID"))?;
            db::query!(
                tx,
                "UPDATE plan_learning_tasks
                 SET position = {position}, gap_id = {gap_id}, gap_skill = {gap_skill},
                     estimated_minutes = {estimated_minutes}, retired_in_revision = NULL
                 WHERE plan_id = {plan_id} AND id = {id} AND retired_in_revision IS NOT NULL
                 RETURNING id"
            ).scalar::<i64>().await?
        } else {
            db::query!(
                tx,
                "INSERT INTO plan_learning_tasks
                   (plan_id, position, gap_id, gap_skill, action, finish_condition, estimated_minutes)
                 VALUES ({plan_id}, {position}, {gap_id}, {gap_skill}, {action}, {finish_condition}, {estimated_minutes})
                 RETURNING id"
            ).insert_returning_id().await?
        }.ok_or_else(|| Error::msg("Learning task write returned no ID"))?;
        for prerequisite_key in prerequisite_keys {
            let &prerequisite = saved
                .get(&prerequisite_key)
                .ok_or_else(|| Error::msg("Learning task prerequisite was not saved"))?;
            db::query!(
                tx,
                "INSERT INTO plan_learning_prerequisites (plan_id, task_id, prerequisite_id)
                 VALUES ({plan_id}, {id}, {prerequisite})"
            )
            .insert()
            .await?;
        }
        saved.insert(key, id);
    }
    Ok(())
}
