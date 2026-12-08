export type SkillLevel = 'beginner' | 'intermediate' | 'advanced';

export interface ProfileSkill {
    catalogId: number | null;
    name: string;
    level: SkillLevel;
}

export interface SavedProfile {
    goal: string;
    version: number;
    experience: string | null;
    noPriorSkills: boolean;
    priorSkillsUnknown?: boolean;
    skills: ProfileSkill[];
}

export const skillLevels: Record<SkillLevel, string> = {
    beginner: 'Beginner',
    intermediate: 'Intermediate',
    advanced: 'Advanced',
};
