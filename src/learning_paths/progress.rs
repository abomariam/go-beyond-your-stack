use laravel::{Error, db};
use serde::{Deserialize, Serialize};

use crate::plans::lock_plan;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Outcome {
    Completed,
    AlreadyKnown,
}

impl Outcome {
    fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::AlreadyKnown => "already_known",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum TaskStatus {
    Remaining,
    Completed,
    AlreadyKnown,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Progress {
    remaining: usize,
    completed: usize,
    already_known: usize,
}

impl Progress {
    pub fn record(&mut self, status: TaskStatus) {
        match status {
            TaskStatus::Remaining => self.remaining += 1,
            TaskStatus::Completed => self.completed += 1,
            TaskStatus::AlreadyKnown => self.already_known += 1,
        }
    }
}

pub(crate) enum OutcomeResult {
    Saved,
    Missing,
    ReadOnly,
    Blocked,
    AlreadyRecorded,
}

#[derive(db::FromRow)]
struct Eligibility {
    status: String,
    read_only: bool,
    blocked: bool,
}

pub(crate) async fn record_outcome(plan_id: i64, task_id: i64, outcome: Outcome) -> laravel::Result<OutcomeResult> {
    db::transaction(async |tx| {
        lock_plan(tx, plan_id).await?;
        let eligibility = db::query!(
            tx,
            "SELECT t.status, (path.analysis_revision <> a.revision OR path.profile_version <> p.version) AS read_only,
                    EXISTS (
                        SELECT 1 FROM plan_learning_prerequisites r
                        JOIN plan_learning_tasks parent ON parent.plan_id = r.plan_id AND parent.id = r.prerequisite_id
                        WHERE r.plan_id = t.plan_id AND r.task_id = t.id AND parent.status = 'remaining'
                    ) AS blocked
             FROM plan_learning_tasks t
             JOIN plan_learning_paths path ON path.plan_id = t.plan_id
             JOIN plan_gap_analyses a ON a.plan_id = t.plan_id
             JOIN plan_profiles p ON p.plan_id = t.plan_id
             WHERE t.plan_id = {plan_id} AND t.id = {task_id} AND t.retired_in_revision IS NULL
               AND path.status = 'ready'"
        )
        .select_as::<Eligibility>()
        .await?
        .into_iter()
        .next();
        let Some(task) = eligibility else {
            return Ok(OutcomeResult::Missing);
        };
        if task.read_only {
            return Ok(OutcomeResult::ReadOnly);
        }
        let status = outcome.as_str();
        if task.status == status {
            return Ok(OutcomeResult::Saved);
        }
        if task.status != "remaining" {
            return Ok(OutcomeResult::AlreadyRecorded);
        }
        if task.blocked {
            return Ok(OutcomeResult::Blocked);
        }
        let applied = db::query!(
            tx,
            "UPDATE plan_learning_tasks SET status = {status}
             WHERE plan_id = {plan_id} AND id = {task_id} AND status = 'remaining' AND retired_in_revision IS NULL
             RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .is_some();
        if !applied {
            return Err(Error::msg("Progress write lost the current task"));
        }
        db::query!(
            tx,
            "UPDATE plan_learning_paths SET progress_version = progress_version + 1 WHERE plan_id = {plan_id}"
        )
        .update()
        .await?;
        Ok(OutcomeResult::Saved)
    })
    .await
}
