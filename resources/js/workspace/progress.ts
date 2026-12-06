import type { SampleTask, TaskId } from './sample';

export type TaskStatus = 'remaining' | 'completed' | 'already_known';
export type TaskOutcome = Exclude<TaskStatus, 'remaining'>;
export type StatusById = Readonly<Record<TaskId, TaskStatus>>;

export const initialStatuses: StatusById = { A: 'remaining', B: 'remaining', C: 'remaining' };

function unmetPrerequisites(task: SampleTask, statusById: StatusById) {
    return task.prerequisiteIds.filter((id) => statusById[id] === 'remaining');
}

export function recordOutcome(
    tasks: readonly SampleTask[],
    statusById: StatusById,
    taskId: TaskId,
    outcome: TaskOutcome,
): StatusById {
    const task = tasks.find(({ id }) => id === taskId);
    if (!task || statusById[taskId] !== 'remaining' || unmetPrerequisites(task, statusById).length > 0) {
        return statusById;
    }

    return { ...statusById, [taskId]: outcome };
}

export function summarizeProgress(tasks: readonly SampleTask[], statusById: StatusById) {
    const counts = { completed: 0, already_known: 0, remaining: 0 };
    const unmetById = new Map<TaskId, readonly TaskId[]>();
    let nextId: TaskId | null = null;

    for (const task of tasks) {
        const status = statusById[task.id];
        counts[status] += 1;

        const unmet = unmetPrerequisites(task, statusById);
        unmetById.set(task.id, unmet);
        if (nextId === null && status === 'remaining' && unmet.length === 0) {
            nextId = task.id;
        }
    }

    return { counts, unmetById, nextId };
}
