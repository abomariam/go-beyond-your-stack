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

export function fetchCurrentPlan(token: string, signal: AbortSignal) {
    return fetch('/api/plans/current', {
        headers: { Authorization: `Bearer ${token}`, Accept: 'application/json' },
        signal,
    });
}

export function submitChat(token: string, action: ChatAction, signal: AbortSignal) {
    return fetch('/api/plans/current/chat', {
        method: 'POST',
        headers: { Authorization: `Bearer ${token}`, Accept: 'application/json', 'Content-Type': 'application/json' },
        body: JSON.stringify(action),
        signal,
    });
}

export function completeTask(token: string, taskId: string, signal: AbortSignal) {
    return fetch('/api/plans/current/path/progress', {
        method: 'PUT',
        headers: { Authorization: `Bearer ${token}`, Accept: 'application/json', 'Content-Type': 'application/json' },
        body: JSON.stringify({ taskId }),
        signal,
    });
}
