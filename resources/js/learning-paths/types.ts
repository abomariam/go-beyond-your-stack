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
    revision: number;
    paceMinutes: number | null;
    analysisRevision: number;
    profileVersion: number;
    goal: string;
    readOnly: boolean;
    tasks: LearningTask[];
    nextTaskId: string | null;
    progress: { completed: number; alreadyKnown: number; remaining: number };
}

export interface RevisionExercise {
    key: string;
    gapId: string;
    gapSkill: string;
    action: string;
    finishCondition: string;
    estimatedMinutes: number;
    prerequisiteKeys: string[];
    retainedTaskId: string | null;
}

export interface PathRevision {
    id: string;
    status: 'working' | 'ready' | 'failed' | 'stale' | 'accepted' | 'declined';
    request: string;
    preview: {
        previous: LearningPath;
        goal: string;
        paceMinutes: number | null;
        tasks: RevisionExercise[];
        progress: LearningPath['progress'];
    } | null;
}

export interface CarriedExercise {
    id: string;
    action: string;
    finishCondition: string;
}
