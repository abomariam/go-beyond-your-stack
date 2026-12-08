use laravel::{Error, db};
use serde::{Deserialize, Serialize};

use crate::plans::{lock_plan, touch};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum TaskStatus {
    Remaining,
    Completed,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Progress {
    remaining: usize,
    completed: usize,
}

impl Progress {
    pub(super) fn record(&mut self, status: TaskStatus) {
        match status {
            TaskStatus::Remaining => self.remaining += 1,
            TaskStatus::Completed => self.completed += 1,
        }
    }
}

pub(crate) enum CompletionResult {
    Saved,
    Missing,
    Blocked,
}

#[derive(db::FromRow)]
struct Eligibility {
    status: String,
    blocked: bool,
}

pub(crate) async fn complete(plan_id: i64, task_id: i64) -> laravel::Result<CompletionResult> {
    db::transaction(async |tx| {
        lock_plan(tx, plan_id).await?;
        let eligibility = db::query!(
            tx,
            "SELECT t.status,
                    EXISTS (
                        SELECT 1 FROM plan_learning_prerequisites r
                        JOIN plan_learning_tasks parent ON parent.plan_id = r.plan_id AND parent.id = r.prerequisite_id
                        WHERE r.plan_id = t.plan_id AND r.task_id = t.id AND parent.status = 'remaining'
                    ) AS blocked
             FROM plan_learning_tasks t
             WHERE t.plan_id = {plan_id} AND t.id = {task_id}"
        )
        .select_as::<Eligibility>()
        .await?
        .into_iter()
        .next();
        let Some(task) = eligibility else {
            return Ok(CompletionResult::Missing);
        };
        if task.status == "completed" {
            return Ok(CompletionResult::Saved);
        }
        if task.blocked {
            return Ok(CompletionResult::Blocked);
        }
        let applied = db::query!(
            tx,
            "UPDATE plan_learning_tasks SET status = 'completed'
             WHERE plan_id = {plan_id} AND id = {task_id} AND status = 'remaining'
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
        touch(tx, plan_id).await?;
        Ok(CompletionResult::Saved)
    })
    .await
}
