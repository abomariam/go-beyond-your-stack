export interface LearningTask {
    id: string;
    gapId: string;
    gapSkill: string;
    action: string;
    finishCondition: string;
    estimatedMinutes: number;
    prerequisiteIds: string[];
}

export interface LearningPath {
    status: 'working' | 'failed' | 'ready';
    analysisRevision: number;
    profileVersion: number;
    goal: string;
    tasks: LearningTask[];
    nextTaskId: string | null;
}
