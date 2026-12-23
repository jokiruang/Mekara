import { post } from '@/lib/api';

export interface ProfileInput {
    name: string;
    school: string;
    domicile: string;
}

export interface OnboardingInput extends ProfileInput {
    source: string;
    note: string;
}

export const saveOnboarding = (input: OnboardingInput) => post('/api/onboarding', input);
export const saveProfile = (input: ProfileInput) => post('/api/profile', input);
