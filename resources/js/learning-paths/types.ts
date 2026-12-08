export type TaskStatus = 'remaining' | 'completed' | 'already_known';
export type TaskOutcome = Exclude<TaskStatus, 'remaining'>;

export interface LearningTask {
    id: string;
    gapId: string;
    gapSkill: string;
    action: string;
    finishCondition: string;
    estimatedMinutes: number;
    prerequisiteIds: string[];
    unmetPrerequisiteIds: string[];
    status: TaskStatus;
}

export interface LearningPath {
    status: 'working' | 'failed' | 'ready';
    analysisRevision: number;
    profileVersion: number;
    goal: string;
    readOnly: boolean;
    tasks: LearningTask[];
    nextTaskId: string | null;
    progress: { completed: number; alreadyKnown: number; remaining: number };
}
