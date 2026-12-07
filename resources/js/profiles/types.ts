export type SkillLevel = 'beginner' | 'intermediate' | 'advanced';

export interface CatalogSkill {
    id: number;
    name: string;
}

export interface ProfileSkill {
    catalogId: number | null;
    name: string;
    level: SkillLevel;
}

interface ProfileFields {
    goal: string;
    noPriorSkills: boolean;
    priorSkillsUnknown?: boolean;
}

export interface ConfirmedProfile extends ProfileFields {
    version: number;
    experience: string | null;
    skills: ProfileSkill[];
}

interface DraftSkill extends Omit<ProfileSkill, 'level'> {
    key: number;
    level: SkillLevel | '';
    assumed?: boolean;
}

export interface ProfileDraft extends ProfileFields {
    expectedVersion: number | null;
    experience: string;
    skills: DraftSkill[];
}

export type SaveProfileRequest = Omit<ProfileDraft, 'skills'> & {
    skills: Omit<DraftSkill, 'key' | 'assumed'>[];
};

export interface IntakeDraft extends ProfileFields {
    experience: string | null;
    skills: (ProfileSkill & { source: 'stated' | 'assumed' })[];
}

export const skillLevels: Record<SkillLevel, string> = {
    beginner: 'Beginner',
    intermediate: 'Intermediate',
    advanced: 'Advanced',
};
