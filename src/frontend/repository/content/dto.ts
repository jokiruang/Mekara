export type ContentCategory = 'latihan' | 'simulasi' | 'subtes';
export type ContentStatus = 'draft' | 'ready' | 'archived';
export type Domain = 'saintek' | 'soshum';
export type QuestionKind = 'pg' | 'majemuk' | 'benar_salah' | 'isian_angka';

export interface ContentRow {
    id: number;
    code: string;
    title: string;
    category: ContentCategory;
    product: string | null;
    question_count: number;
    duration_minutes: number;
    status: ContentStatus;
    revising: boolean;
}

export interface SectionConfig {
    id: number | null;
    subtest: string;
    question_target: number;
    duration_minutes: number;
    /** Jumlah soal Saintek di LIP, sisanya Soshum. Kosong berarti bebas. */
    saintek_target: number | null;
}

export interface ContentInfo {
    id: number | null;
    code: string;
    title: string;
    category: ContentCategory;
    internal_note: string;
    transition_seconds: number;
    sections: SectionConfig[];
}

export interface QuestionSlot {
    id: number;
    complete: boolean;
    domain: Domain | null;
}

export interface EditorSection extends SectionConfig {
    id: number;
    questions: QuestionSlot[];
}

export interface EditorContent {
    id: number;
    code: string;
    title: string;
    category: ContentCategory;
    status: ContentStatus;
    revising: boolean;
    sections: EditorSection[];
}

export interface AnswerOption {
    label: string;
    body: string;
    is_correct: boolean;
}

export interface Statement {
    body: string;
    correct: boolean | null;
}

export interface Question {
    kind: QuestionKind;
    domain: Domain | null;
    topic: string;
    difficulty: 'mudah' | 'sedang' | 'sulit';
    stimulus: string;
    image_path: string | null;
    image_url: string | null;
    body: string;
    explanation: string;
    quick_trick: string;
    options: AnswerOption[];
    statements: Statement[];
    numeric_answer: string;
    numeric_tolerance: string;
}

export interface ImportRow {
    row: number;
    subtest: string;
    body: string;
    kind: string;
    problems: string[];
}

export interface ImportPreview {
    batch_id: number;
    valid: number;
    invalid: number;
    images: number;
    unused_images: string[];
    rows: ImportRow[];
}

export interface BulkSummary {
    deletable: string[];
    archivable: string[];
    /** Sudah diarsipkan dan tidak bisa dihapus. */
    kept: string[];
}

export interface PreviewContent {
    id: number;
    title: string;
    sections: { subtest: string; duration_minutes: number; questions: Question[] }[];
}
