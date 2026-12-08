export type TaskStatus = 'remaining' | 'completed';

export interface LearningTask {
    id: string;
    gapId: string;
    gapSkill: string;
    title: string;
    description: string;
    estimatedMinutes: number;
    unmetPrerequisiteIds: string[];
    status: TaskStatus;
}

export interface LearningPath {
    revision: number;
    paceMinutes: number | null;
    goal: string;
    tasks: LearningTask[];
    nextTaskId: string | null;
    progress: { completed: number; remaining: number };
}
