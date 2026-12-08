import type { LearningPath } from './learning-paths/types';

const goalKeyPrefix = 'go-beyond-your-stack:goal:';
const planLinkPrefix = '/plans/view#';
const planTokenPattern = /^[A-Za-z0-9]{43}$/;

type GoalEntry = {
    goal: string;
    savedAt: number;
    profileVersion: number;
};

export type SavedGoal = {
    token: string;
    planUrl: string;
    goal: string;
    savedAt: number;
};

export type GoalSummary = {
    goal: { title: string; createdAt: number; hasProfile: boolean };
    path: (Pick<LearningPath, 'status' | 'readOnly' | 'progress'> & {
        remainingMinutes: number;
        nextTask: string | null;
    }) | null;
};

export type GoalDetails = GoalSummary | 'missing' | 'unavailable';

export async function fetchGoalDetails(token: string, signal: AbortSignal): Promise<GoalDetails> {
    try {
        const response = await fetch('/api/plans/current/summary', {
            headers: { Authorization: 'Bearer ' + token, Accept: 'application/json' },
            signal,
        });
        if (response.status === 404) return 'missing';
        if (response.ok) return await response.json() as GoalSummary;
    } catch {
        return 'unavailable';
    }
    return 'unavailable';
}

function parseEntry(value: string | null): GoalEntry | null {
    if (!value) return null;
    try {
        const entry: Partial<GoalEntry> | null = JSON.parse(value);
        if (typeof entry?.goal === 'string' && typeof entry.savedAt === 'number'
            && typeof entry.profileVersion === 'number') {
            return { goal: entry.goal, savedAt: entry.savedAt, profileVersion: entry.profileVersion };
        }
    } catch {
        return null;
    }
    return null;
}

export function rememberGoal(planUrl: string, goal: string, profileVersion = 0) {
    if (!goal.trim() || !planUrl.startsWith(planLinkPrefix)) return;
    const token = planUrl.slice(planLinkPrefix.length);
    if (!planTokenPattern.test(token)) return;

    try {
        const storage = window.localStorage;
        const key = goalKeyPrefix + token;
        const previous = parseEntry(storage.getItem(key));
        if (previous && (previous.profileVersion > profileVersion
            || (previous.profileVersion === profileVersion && previous.goal === goal))) return;
        const entry: GoalEntry = { goal, savedAt: previous?.savedAt ?? Date.now(), profileVersion };
        storage.setItem(key, JSON.stringify(entry));
    } catch {
        // A saved plan remains accessible through its link if browser storage is unavailable.
    }
}

export function readGoalHistory(): SavedGoal[] | null {
    try {
        const storage = window.localStorage;
        const goals: SavedGoal[] = [];
        for (let index = 0; index < storage.length; index++) {
            const key = storage.key(index);
            if (!key?.startsWith(goalKeyPrefix)) continue;
            const token = key.slice(goalKeyPrefix.length);
            if (!planTokenPattern.test(token)) continue;
            const entry = parseEntry(storage.getItem(key));
            if (entry) {
                goals.push({ token, planUrl: planLinkPrefix + token, goal: entry.goal, savedAt: entry.savedAt });
            }
        }
        return goals.sort((first, second) => second.savedAt - first.savedAt);
    } catch {
        return null;
    }
}
