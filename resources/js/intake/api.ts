import type { ConfirmedProfile, IntakeDraft } from '../profiles/types';
import type { GapAnalysis } from '../gaps/types';
import type { CarriedExercise, LearningPath, PathRevision, TaskOutcome } from '../learning-paths/types';

export interface PlanMessage {
    role: string;
    body: string;
}

export interface SavedPlanData {
    messages: PlanMessage[];
    profile: ConfirmedProfile | null;
    chat?: { status: 'idle' | 'working' | 'failed'; turn: number };
    analysis?: GapAnalysis;
    path?: LearningPath;
    revision?: PathRevision;
    pathHistory?: LearningPath[];
    carriedCompleted?: CarriedExercise[];
    intake?: {
        status: 'ready' | 'working' | 'failed' | 'question' | 'draft';
        turn: number;
        draft: IntakeDraft | null;
    };
}

export function retryLearningPath(token: string, signal: AbortSignal) {
    return fetch('/api/plans/current/path/retry', {
        method: 'POST',
        headers: { Authorization: `Bearer ${token}`, Accept: 'application/json' },
        signal,
    });
}

export function saveTaskOutcome(token: string, taskId: string, outcome: TaskOutcome, signal: AbortSignal) {
    return fetch('/api/plans/current/path/progress', {
        method: 'PUT',
        headers: { Authorization: `Bearer ${token}`, Accept: 'application/json', 'Content-Type': 'application/json' },
        body: JSON.stringify({taskId, outcome}),
        signal,
    });
}

export function submitPathRevision(token: string, proposalId: string, action: 'accept' | 'decline' | 'retry', signal: AbortSignal) {
    return fetch('/api/plans/current/path/revision', {
        method: 'POST',
        headers: { Authorization: `Bearer ${token}`, Accept: 'application/json', 'Content-Type': 'application/json' },
        body: JSON.stringify({proposalId, action}),
        signal,
    });
}

export type IntakeAction =
    | { action: 'start' | 'retry'; turn: number }
    | { action: 'answer'; turn: number; message: string };

export type ChatAction = IntakeAction | { action: 'message'; turn: number; message: string };

export function fetchCurrentPlan(token: string, signal: AbortSignal) {
    return fetch('/api/plans/current', {
        headers: { Authorization: `Bearer ${token}`, Accept: 'application/json' },
        signal,
    });
}

export function submitChat(token: string, confirmed: boolean, action: ChatAction, signal: AbortSignal) {
    return fetch(confirmed ? '/api/plans/current/chat' : '/api/plans/current/intake', {
        method: 'POST',
        headers: { Authorization: `Bearer ${token}`, Accept: 'application/json', 'Content-Type': 'application/json' },
        body: JSON.stringify(action),
        signal,
    });
}
