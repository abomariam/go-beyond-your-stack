mod progress;
mod storage;

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
};

use serde::Deserialize;

use crate::{
    coaching::{CoachError, nonblank},
    gaps::PracticeGap,
};

pub(crate) use progress::{CompletionResult, complete};
pub(crate) use storage::{LearningPath, load, persist};

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Exercise {
    key: String,
    #[schemars(description = "Exact skill name from a requirement that still needs practice")]
    skill: String,
    #[schemars(description = "Short exercise title of up to 80 characters")]
    title: String,
    #[schemars(description = "Detailed plain-text instructions with an observable result")]
    description: String,
    estimated_minutes: i32,
    prerequisite_keys: Vec<String>,
    retained_task_id: Option<String>,
}

pub(crate) struct Task {
    key: String,
    gap_id: String,
    gap_skill: String,
    title: String,
    description: String,
    estimated_minutes: i32,
    prerequisite_keys: Vec<String>,
    retained_task_id: Option<String>,
}

pub(crate) fn prepare(
    exercises: Vec<Exercise>,
    gaps: &[PracticeGap<'_>],
    previous: Option<&LearningPath>,
    pace: Option<i32>,
) -> Result<Vec<Task>, CoachError> {
    if pace.is_some_and(|minutes| minutes <= 0) {
        return Err(CoachError::InvalidReply("practice-session limit must be positive"));
    }
    let skill_gaps: HashMap<_, _> = gaps.iter().map(|gap| (gap.skill.to_lowercase(), gap.id)).collect();
    let old: HashMap<_, _> = previous
        .into_iter()
        .flat_map(|path| &path.tasks)
        .map(|task| (task.id.as_str(), task))
        .collect();
    let mut retained = HashSet::new();
    let mut satisfied = HashSet::new();
    let mut proposal = Vec::with_capacity(exercises.len());
    for mut exercise in exercises {
        let gap_id = *skill_gaps
            .get(&exercise.skill.trim().to_lowercase())
            .ok_or(CoachError::InvalidReply(
                "exercise references an unknown or covered skill",
            ))?;
        let mut already_satisfied = false;
        if let Some(id) = &exercise.retained_task_id {
            let task = old
                .get(id.as_str())
                .filter(|task| task.gap_id == gap_id)
                .ok_or(CoachError::InvalidReply(
                    "revision retains an exercise outside its skill gap",
                ))?;
            if !retained.insert(id.clone()) {
                return Err(CoachError::InvalidReply("revision repeats a retained exercise"));
            }
            if (!exercise.title.trim().is_empty() && exercise.title.trim() != task.title)
                || (!exercise.description.trim().is_empty() && exercise.description.trim() != task.description)
            {
                return Err(CoachError::InvalidReply(
                    "revision changed the content of a retained exercise",
                ));
            }
            exercise.title.clone_from(&task.title);
            exercise.description.clone_from(&task.description);
            already_satisfied = task.status != progress::TaskStatus::Remaining;
            if already_satisfied {
                satisfied.insert(exercise.key.trim().to_owned());
            }
        }
        if !already_satisfied && pace.is_some_and(|limit| exercise.estimated_minutes > limit) {
            return Err(CoachError::InvalidReply("exercise exceeds the practice-session limit"));
        }
        proposal.push((exercise, gap_id));
    }
    let tasks = validate(proposal, gaps)?;
    if tasks
        .iter()
        .any(|task| satisfied.contains(&task.key) && task.prerequisite_keys.iter().any(|key| !satisfied.contains(key)))
    {
        return Err(CoachError::InvalidReply("satisfied exercise has an unmet prerequisite"));
    }
    Ok(tasks)
}

fn validate(exercises: Vec<(Exercise, &str)>, gaps: &[PracticeGap<'_>]) -> Result<Vec<Task>, CoachError> {
    let gap_names: HashMap<_, _> = gaps.iter().map(|gap| (gap.id, gap.skill)).collect();
    let mut covered = HashSet::new();
    let mut keys = HashSet::new();
    let mut tasks = Vec::with_capacity(exercises.len());

    for (exercise, gap_id) in exercises {
        let key = nonblank(exercise.key)?;
        if !keys.insert(key.clone()) {
            return Err(CoachError::InvalidReply("learning path repeats an exercise key"));
        }
        let gap_id = gap_id.to_owned();
        let &gap_skill = gap_names.get(gap_id.as_str()).ok_or(CoachError::InvalidReply(
            "learning path references an unknown or covered gap",
        ))?;
        covered.insert(gap_id.clone());
        if exercise.estimated_minutes <= 0 {
            return Err(CoachError::InvalidReply(
                "learning path contains a nonpositive estimate",
            ));
        }
        let mut prerequisites = HashSet::new();
        for prerequisite in exercise.prerequisite_keys {
            if !prerequisites.insert(nonblank(prerequisite)?) {
                return Err(CoachError::InvalidReply("learning path repeats a prerequisite"));
            }
        }
        let mut prerequisite_keys: Vec<_> = prerequisites.into_iter().collect();
        prerequisite_keys.sort_unstable();
        let title = nonblank(exercise.title)?;
        if title.chars().count() > 80 || title.lines().count() > 1 {
            return Err(CoachError::InvalidReply(
                "exercise title must fit on one line of up to 80 characters",
            ));
        }
        tasks.push(Task {
            key,
            gap_id,
            gap_skill: gap_skill.to_owned(),
            title,
            description: nonblank(exercise.description)?,
            estimated_minutes: exercise.estimated_minutes,
            prerequisite_keys,
            retained_task_id: exercise.retained_task_id,
        });
    }
    if covered.len() != gaps.len() {
        return Err(CoachError::InvalidReply(
            "learning path does not address every saved gap",
        ));
    }
    let order = order_tasks(&tasks)?;
    let mut tasks: Vec<_> = tasks.into_iter().map(Some).collect();
    Ok(order
        .into_iter()
        .map(|index| tasks[index].take().expect("unique ordered task index"))
        .collect())
}

fn order_tasks(tasks: &[Task]) -> Result<Vec<usize>, CoachError> {
    let indexes: HashMap<_, _> = tasks
        .iter()
        .enumerate()
        .map(|(index, task)| (task.key.as_str(), index))
        .collect();
    let mut dependents = vec![Vec::new(); tasks.len()];
    let mut remaining = Vec::with_capacity(tasks.len());
    let mut available = BinaryHeap::new();
    for (index, task) in tasks.iter().enumerate() {
        remaining.push(task.prerequisite_keys.len());
        if task.prerequisite_keys.is_empty() {
            available.push(Reverse(index));
        }
        for key in &task.prerequisite_keys {
            let &prerequisite = indexes.get(key.as_str()).ok_or(CoachError::InvalidReply(
                "learning path references an unknown prerequisite",
            ))?;
            dependents[prerequisite].push(index);
        }
    }
    // Pick the original proposal position among available tasks for a stable order.
    let mut order = Vec::with_capacity(tasks.len());
    while let Some(Reverse(index)) = available.pop() {
        order.push(index);
        for &dependent in &dependents[index] {
            remaining[dependent] -= 1;
            if remaining[dependent] == 0 {
                available.push(Reverse(dependent));
            }
        }
    }
    if order.len() != tasks.len() {
        return Err(CoachError::InvalidReply("learning path prerequisites contain a cycle"));
    }
    Ok(order)
}
