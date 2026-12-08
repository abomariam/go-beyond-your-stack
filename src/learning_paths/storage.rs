use std::collections::{HashMap, HashSet};

use laravel::{
    Error,
    db::{self, AnyTransaction},
};
use serde::{Deserialize, Serialize};

use super::{
    Task,
    progress::{Progress, TaskStatus},
};

#[derive(db::FromRow)]
struct PathRow {
    revision: i32,
    progress_version: i32,
    pace_minutes: Option<i32>,
    goal: String,
    tasks: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LearningPath {
    pub(crate) revision: i32,
    #[serde(skip)]
    pub(crate) progress_version: i32,
    pub(crate) pace_minutes: Option<i32>,
    pub(crate) goal: String,
    pub(crate) tasks: Vec<SavedTask>,
    pub(crate) next_task_id: Option<String>,
    progress: Progress,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PathSummary {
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
        let next_task = self
            .next_task_id
            .and_then(|id| self.tasks.into_iter().find(|task| task.id == id).map(|task| task.title));
        PathSummary {
            progress: self.progress,
            remaining_minutes,
            next_task,
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SavedTask {
    pub(crate) id: String,
    pub(super) gap_id: String,
    pub(super) gap_skill: String,
    pub(crate) title: String,
    pub(super) description: String,
    pub(super) estimated_minutes: i32,
    #[serde(skip_serializing)]
    pub(crate) prerequisite_ids: Vec<String>,
    pub(super) status: TaskStatus,
    #[serde(default)]
    pub(super) unmet_prerequisite_ids: Vec<String>,
}

pub(crate) async fn load(tx: &mut AnyTransaction<'_>, plan_id: i64) -> laravel::Result<Option<LearningPath>> {
    db::query!(
        tx,
        "SELECT p.revision, p.progress_version, p.pace_minutes, p.goal,
                COALESCE((SELECT json_agg(json_build_object(
                    'id', t.id::text, 'gapId', t.gap_id, 'gapSkill', t.gap_skill,
                    'title', t.title, 'description', t.description,
                    'estimatedMinutes', t.estimated_minutes, 'status', t.status,
                    'prerequisiteIds', COALESCE((
                       SELECT json_agg(parent.id::text ORDER BY parent.position)
                       FROM plan_learning_prerequisites r
                       JOIN plan_learning_tasks parent ON parent.plan_id = r.plan_id AND parent.id = r.prerequisite_id
                       WHERE r.plan_id = t.plan_id AND r.task_id = t.id), '[]'::json)
                ) ORDER BY t.position)::text FROM plan_learning_tasks t WHERE t.plan_id = p.plan_id), '[]') AS tasks
         FROM plan_learning_paths p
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
            if next_task_id.is_none() && task.status == TaskStatus::Remaining && task.unmet_prerequisite_ids.is_empty()
            {
                next_task_id = Some(task.id.clone());
            }
        }
        Ok(LearningPath {
            revision: row.revision,
            progress_version: row.progress_version,
            pace_minutes: row.pace_minutes,
            goal: row.goal,
            tasks,
            next_task_id,
            progress,
        })
    })
    .transpose()
}

pub(crate) async fn persist(
    tx: &mut AnyTransaction<'_>,
    plan_id: i64,
    profile_version: i32,
    analysis_revision: i32,
    goal: &str,
    pace_minutes: Option<i32>,
    tasks: Vec<Task>,
) -> laravel::Result<LearningPath> {
    db::query!(
        tx,
        "INSERT INTO plan_learning_paths AS path (plan_id, profile_version, analysis_revision, goal, pace_minutes)
         VALUES ({plan_id}, {profile_version}, {analysis_revision}, {goal}, {pace_minutes})
         ON CONFLICT (plan_id) DO UPDATE SET profile_version = EXCLUDED.profile_version,
            analysis_revision = EXCLUDED.analysis_revision, goal = EXCLUDED.goal,
            pace_minutes = EXCLUDED.pace_minutes, revision = path.revision + 1"
    )
    .statement()
    .await?;
    db::query!(tx, "DELETE FROM plan_learning_prerequisites WHERE plan_id = {plan_id}")
        .delete()
        .await?;
    let retained_ids: Vec<i64> = tasks
        .iter()
        .filter_map(|task| task.retained_task_id.as_deref())
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(|_| Error::msg("Invalid retained task ID"))?;
    let retained_json = serde_json::to_string(&retained_ids).map_err(|_| Error::msg("Invalid retained tasks"))?;
    db::query!(
        tx,
        "DELETE FROM plan_learning_tasks WHERE plan_id = {plan_id} AND id NOT IN (
        SELECT value::bigint FROM jsonb_array_elements_text(CAST({retained_json} AS text)::jsonb)
    )"
    )
    .delete()
    .await?;

    let mut saved: HashMap<String, i64> = HashMap::new();
    for (index, task) in tasks.into_iter().enumerate() {
        let position = i32::try_from(index).map_err(|_| Error::msg("Too many learning tasks"))?;
        let Task {
            key,
            gap_id,
            gap_skill,
            title,
            description,
            estimated_minutes,
            prerequisite_keys,
            retained_task_id,
        } = task;
        let id = if let Some(retained) = retained_task_id {
            let id = retained
                .parse::<i64>()
                .map_err(|_| Error::msg("Invalid retained task ID"))?;
            db::query!(
                tx,
                "UPDATE plan_learning_tasks
                 SET position = {position}, gap_id = {gap_id}, gap_skill = {gap_skill},
                     estimated_minutes = {estimated_minutes}
                 WHERE plan_id = {plan_id} AND id = {id}
                 RETURNING id"
            )
            .scalar::<i64>()
            .await?
        } else {
            db::query!(
                tx,
                "INSERT INTO plan_learning_tasks
                   (plan_id, position, gap_id, gap_skill, title, description, estimated_minutes)
                 VALUES ({plan_id}, {position}, {gap_id}, {gap_skill}, {title}, {description}, {estimated_minutes})
                 RETURNING id"
            )
            .insert_returning_id()
            .await?
        }
        .ok_or_else(|| Error::msg("Learning task write returned no ID"))?;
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
    load(tx, plan_id)
        .await?
        .ok_or_else(|| Error::msg("Saved path was not found"))
}
