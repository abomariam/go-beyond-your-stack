import type { ProfileSkill, SkillLevel } from '../profiles/types';

export interface GapAnalysis {
    profileVersion: number;
    revision: number;
    goal: string;
    requirements: {
        id: string;
        catalogId: number | null;
        skill: string;
        status: 'met' | 'partial' | 'missing';
        targetLevel: SkillLevel;
        evidence: ProfileSkill[];
        experienceQuote: string | null;
        rationale: string;
        remainingOutcome: string | null;
    }[];
}
