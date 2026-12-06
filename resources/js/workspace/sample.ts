export const sampleGoal = 'Build my first book API with FastAPI';

export const learnerMessage =
    "I've built REST APIs with Laravel for three years. I want to build my first book API with FastAPI. I'm new to Python.";

export const assistantReply =
    'You already know how to design REST endpoints from your Laravel work. Start with a Python function that returns a book, then connect it to a FastAPI route and validate the book ID.';

export interface SampleProfile {
    readonly goal: string;
    readonly experience: string;
    readonly skills: readonly {
        readonly catalogId: number;
        readonly name: string;
        readonly level: 'Beginner' | 'Intermediate' | 'Advanced';
    }[];
}

export const sampleProfile: SampleProfile = {
    goal: sampleGoal,
    experience: 'Three years building REST APIs with Laravel.',
    skills: [
        { catalogId: 377, name: 'REST API', level: 'Intermediate' },
        { catalogId: 4, name: 'Laravel', level: 'Intermediate' },
        { catalogId: 75, name: 'Python', level: 'Beginner' },
    ],
};

interface Gap {
    readonly catalogId: number;
    readonly label: string;
    readonly reason: string;
}

export interface SampleAnalysis {
    readonly credit: string;
    readonly gaps: Readonly<Record<'python-response' | 'fastapi-routing', Gap>>;
}

export const sampleAnalysis: SampleAnalysis = {
    credit: 'Your REST experience transfers. You already design resource endpoints for your Laravel APIs.',
    gaps: {
        'python-response': {
            catalogId: 75,
            label: 'Python response function',
            reason: 'You’re new to Python. Practice returning book data from a function before connecting it to a route.',
        },
        'fastapi-routing': {
            catalogId: 430,
            label: 'FastAPI routing',
            reason: 'You know routing in Laravel. In FastAPI, practice connecting a function to a route and validating a path parameter.',
        },
    },
};

export type TaskId = 'A' | 'B' | 'C';

export interface SampleTask {
    readonly id: TaskId;
    readonly action: string;
    readonly finishCondition: string;
    readonly estimatedMinutes: number;
    readonly gapId: keyof SampleAnalysis['gaps'];
    readonly prerequisiteIds: readonly TaskId[];
}

export const sampleTasks = [
    {
        id: 'A',
        action: 'Write a Python function that returns a book',
        finishCondition: 'Calling the function with 7 returns a dictionary containing {"id": 7}.',
        estimatedMinutes: 20,
        gapId: 'python-response',
        prerequisiteIds: [],
    },
    {
        id: 'B',
        action: 'Expose the function as a FastAPI route',
        finishCondition:
            'GET /books/{book_id} calls your function. Requesting /books/7 returns HTTP 200 and the book from A as JSON.',
        estimatedMinutes: 30,
        gapId: 'fastapi-routing',
        prerequisiteIds: ['A'],
    },
    {
        id: 'C',
        action: 'Validate the book ID as an integer',
        finishCondition:
            'Requesting /books/abc returns HTTP 422. Requesting /books/7 still returns HTTP 200 with the book.',
        estimatedMinutes: 15,
        gapId: 'fastapi-routing',
        prerequisiteIds: ['B'],
    },
] as const satisfies readonly SampleTask[];
