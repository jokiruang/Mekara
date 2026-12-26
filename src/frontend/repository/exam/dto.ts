import type { QuestionKind } from '@/repository/content/dto';

export type Answer = string | string[] | (boolean | null)[] | null;

export interface ExamQuestion {
    id: number;
    kind: QuestionKind;
    stimulus: string;
    body: string;
    image_url: string | null;
    options: { label: string; body: string }[];
    statements: string[];
}

export interface ReviewQuestion extends ExamQuestion {
    key: string;
    correct_options: string[];
    correct_statements: (boolean | null)[];
    explanation: string;
    quick_trick: string | null;
    excluded: boolean;
    answer: Answer;
    is_correct: boolean | null;
    favorite: boolean;
}

export interface ReviewSection {
    subtest: string;
    questions: ReviewQuestion[];
}

export interface RoomSection {
    id: number;
    subtest: string;
    question_count: number;
    duration_minutes: number;
    status: 'waiting' | 'active' | 'done';
    starts_at: number | null;
    deadline_at: number | null;
}

export interface AnswerDraft {
    question_id: number;
    answer: Answer;
    flagged: boolean;
    revision: number;
}

export interface Room {
    id: number;
    content_id: number;
    title: string;
    mode: 'latihan' | 'simulasi' | 'subtes';
    attempt_no: number;
    finished: boolean;
    now: number;
    owned: boolean;
    sections: RoomSection[];
    questions: ExamQuestion[];
    answers: AnswerDraft[];
}

export interface OwnedContent {
    id: number;
    code: string;
    title: string;
    category: string;
    product_name: string | null;
    question_count: number;
    duration_minutes: number;
    attempts_used: number;
    active_attempt_id: number | null;
    best_accuracy: number | null;
}

export interface AttemptRow {
    id: number;
    attempt_no: number;
    status: 'active' | 'finished';
    correct_count: number | null;
    valid_count: number | null;
    started_at: string;
    finished_at: string | null;
}

export interface TrackerPoint {
    attempt_id: number;
    title: string;
    category: string;
    finished_at: string;
    correct: number | null;
    valid: number | null;
    sections: { subtest: string; correct: number; valid: number }[] | null;
}

export interface Notice {
    kind: string;
    text: string;
    href: string;
    at: string;
}

export interface DomainResult {
    domain: string;
    correct: number;
    wrong: number;
    blank: number;
    accuracy: number;
}

export interface SectionResult {
    subtest: string;
    correct: number;
    wrong: number;
    blank: number;
    accuracy: number | null;
    seconds: number;
    domains: DomainResult[];
}

export interface ExamResult extends Omit<SectionResult, 'subtest' | 'domains'> {
    id: number;
    content_id: number;
    title: string;
    mode: string;
    attempt_no: number;
    sections: SectionResult[];
}
