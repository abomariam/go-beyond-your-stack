import type { LearningPath } from '../learning-paths/types';
import type { SavedProfile } from '../profiles/types';

export interface PlanMessage {
    role: 'learner' | 'assistant';
    body: string;
}

export interface SavedPlanData {
    version: string;
    messages: PlanMessage[];
    chat: { status: 'ready' | 'idle' | 'working' | 'failed'; turn: number };
    profile: SavedProfile | null;
    path: LearningPath | null;
}

export type ChatAction = { action: 'start' | 'retry'; turn: number }
    | { action: 'message'; turn: number; message: string };

export function fetchCurrentPlan(planId: string, signal: AbortSignal) {
    return fetch(`/api/plans/${planId}`, {
        headers: { Accept: 'application/json' },
        signal,
    });
}

export function submitChat(planId: string, action: ChatAction, signal: AbortSignal) {
    return fetch(`/api/plans/${planId}/chat`, {
        method: 'POST',
        headers: { Accept: 'application/json', 'Content-Type': 'application/json' },
        body: JSON.stringify(action),
        signal,
    });
}

export function completeTask(planId: string, taskId: string, signal: AbortSignal) {
    return fetch(`/api/plans/${planId}/path/progress`, {
        method: 'PUT',
        headers: { Accept: 'application/json', 'Content-Type': 'application/json' },
        body: JSON.stringify({ taskId }),
        signal,
    });
}
