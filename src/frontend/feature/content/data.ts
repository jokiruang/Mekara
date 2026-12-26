import { activeSubtestLabel, domainLabel, subtestLabel } from '@/lib/subtest';
import type {
    ContentCategory,
    ContentInfo,
    ContentStatus,
    Question,
    QuestionKind,
    SectionConfig,
} from '@/repository/content/dto';
import type { Column, Option, Tone } from '@/types';

export const contentColumns: Column[] = [
    { key: 'code', label: 'Kode' },
    { key: 'title', label: 'Nama TryOut' },
    { key: 'category', label: 'Kategori', align: 'center' },
    { key: 'product', label: 'Produk' },
    { key: 'questions', label: 'Soal', align: 'center' },
    { key: 'duration', label: 'Durasi', align: 'center' },
    { key: 'status', label: 'Status', align: 'center' },
];

export const categoryLabel: Record<ContentCategory, string> = {
    latihan: 'Latihan',
    simulasi: 'Simulasi',
    subtes: 'Subtes',
};
export const statusLabel: Record<ContentStatus, string> = { draft: 'Draft', ready: 'Siap', archived: 'Arsip' };
export const statusTone: Record<ContentStatus, Tone> = { draft: 'gray', ready: 'blue', archived: 'red' };

const toOptions = (labels: Record<string, string>): Option[] =>
    Object.entries(labels).map(([value, label]) => ({ value, label }));

export const categoryOptions = toOptions(categoryLabel);
export const statusOptions = toOptions(statusLabel);
export const productOptions: Option[] = [
    { value: 'ada', label: 'Sudah masuk produk' },
    { value: 'belum', label: 'Belum masuk produk' },
];

export const subtests = subtestLabel;
export const subtestOptions = toOptions(activeSubtestLabel);
export const domainOptions = toOptions(domainLabel);

const defaults: Record<string, [number, number]> = {
    pu: [30, 30],
    ppu: [20, 15],
    pbm: [20, 25],
    pk: [20, 20],
    lip: [30, 42],
    lbe: [20, 20],
    pm: [20, 43],
};

export function defaultSection(subtest: string): SectionConfig {
    const [question_target, duration_minutes] = defaults[subtest];
    return { id: null, subtest, question_target, duration_minutes, saintek_target: null };
}

export const defaultSections = (category: ContentCategory): SectionConfig[] =>
    category === 'subtes' ? [defaultSection('pu')] : Object.keys(defaults).map(defaultSection);

export const emptyContent = (): ContentInfo => ({
    id: null,
    code: '',
    title: '',
    category: 'simulasi',
    internal_note: '',
    transition_seconds: 10,
    sections: defaultSections('simulasi'),
});

export const kindLabel: Record<QuestionKind, string> = {
    pg: 'Pilihan ganda',
    majemuk: 'Pilihan majemuk',
    benar_salah: 'Benar/salah',
    isian_angka: 'Isian angka',
};
export const kindOptions = toOptions(kindLabel);
export const difficultyOptions = toOptions({ mudah: 'Mudah', sedang: 'Sedang', sulit: 'Sulit' });

export const emptyQuestion = (): Question => ({
    kind: 'pg',
    domain: null,
    topic: '',
    difficulty: 'sedang',
    stimulus: '',
    image_path: null,
    image_url: null,
    body: '',
    explanation: '',
    quick_trick: '',
    options: ['A', 'B', 'C', 'D', 'E'].map((label) => ({ label, body: '', is_correct: false })),
    statements: [{ body: '', correct: null }],
    numeric_answer: '',
    numeric_tolerance: '0',
});
