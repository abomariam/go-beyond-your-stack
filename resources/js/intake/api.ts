import type { ConfirmedProfile, IntakeDraft } from '../profiles/types';

export interface PlanMessage {
    role: string;
    body: string;
}

export interface SavedPlanData {
    messages: PlanMessage[];
    profile: ConfirmedProfile | null;
    intake?: {
        status: 'ready' | 'working' | 'failed' | 'question' | 'draft';
        turn: number;
        draft: IntakeDraft | null;
    };
}

export type IntakeAction =
    | { action: 'start' | 'retry'; turn: number }
    | { action: 'answer'; turn: number; message: string };

export function fetchCurrentPlan(token: string, signal: AbortSignal) {
    return fetch('/api/plans/current', {
        headers: { Authorization: `Bearer ${token}`, Accept: 'application/json' },
        signal,
    });
}

export function submitIntake(token: string, action: IntakeAction, signal: AbortSignal) {
    return fetch('/api/plans/current/intake', {
        method: 'POST',
        headers: { Authorization: `Bearer ${token}`, Accept: 'application/json', 'Content-Type': 'application/json' },
        body: JSON.stringify(action),
        signal,
    });
}
