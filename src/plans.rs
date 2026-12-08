use laravel::{Error, db};
use serde_json::json;

#[derive(db::FromRow, serde::Deserialize, serde::Serialize)]
pub struct PlanMessage {
    pub role: String,
    pub body: String,
}

#[derive(db::FromRow)]
pub(crate) struct GoalRow {
    id: i64,
    title: String,
    created_at: i64,
    has_path: bool,
    completed: i64,
    remaining: i64,
    remaining_minutes: i64,
    next_task: Option<String>,
}

impl GoalRow {
    pub(crate) fn into_summary(self) -> serde_json::Value {
        let path = self.has_path.then(|| {
            json!({
                "progress": { "completed": self.completed, "remaining": self.remaining },
                "remainingMinutes": self.remaining_minutes,
                "nextTask": self.next_task,
            })
        });
        json!({
            "id": self.id.to_string(),
            "planUrl": plan_url(self.id),
            "goal": { "title": self.title, "createdAt": self.created_at },
            "path": path,
        })
    }
}

pub(crate) fn plan_url(plan_id: i64) -> String {
    format!("/plans/{plan_id}")
}

pub(crate) async fn list_goals() -> laravel::Result<Vec<GoalRow>> {
    db::query!(
        "SELECT p.id, COALESCE(profile.goal, (
                    SELECT body FROM plan_messages WHERE plan_id = p.id ORDER BY id LIMIT 1
                )) AS title,
                CAST(EXTRACT(EPOCH FROM p.created_at) * 1000 AS BIGINT) AS created_at,
                path.plan_id IS NOT NULL AS has_path,
                progress.completed, progress.remaining, progress.remaining_minutes,
                (SELECT t.title FROM plan_learning_tasks t
                 WHERE t.plan_id = path.plan_id AND t.status = 'remaining'
                   AND NOT EXISTS (
                       SELECT 1 FROM plan_learning_prerequisites r
                       JOIN plan_learning_tasks parent
                         ON parent.plan_id = r.plan_id AND parent.id = r.prerequisite_id
                       WHERE r.plan_id = t.plan_id AND r.task_id = t.id
                         AND parent.status = 'remaining'
                   )
                 ORDER BY t.position LIMIT 1) AS next_task
         FROM plans p
         LEFT JOIN plan_profiles profile ON profile.plan_id = p.id
         LEFT JOIN plan_learning_paths path ON path.plan_id = p.id
         CROSS JOIN LATERAL (
             SELECT COUNT(*) FILTER (WHERE status = 'completed') AS completed,
                    COUNT(*) FILTER (WHERE status = 'remaining') AS remaining,
                    COALESCE(SUM(estimated_minutes) FILTER (WHERE status = 'remaining'), 0) AS remaining_minutes
             FROM plan_learning_tasks WHERE plan_id = path.plan_id
         ) progress
         ORDER BY p.created_at DESC, p.id DESC"
    )
    .select_as::<GoalRow>()
    .await
}

/// Return the plan ID after the opening message and ready turn are committed.
pub async fn create_plan(opening_message: &str) -> laravel::Result<i64> {
    db::transaction(async |tx| {
        let plan_id = db::query!(tx, "INSERT INTO plans DEFAULT VALUES RETURNING id")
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
        Ok(plan_id)
    })
    .await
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

pub(crate) async fn find_plan(plan_id: i64) -> laravel::Result<Option<i64>> {
    db::query!("SELECT id FROM plans WHERE id = {plan_id}")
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
