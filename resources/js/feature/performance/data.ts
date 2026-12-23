import type { TrackerPoint } from '@/repository/exam/dto';

export const accuracyOf = (point: { correct: number | null; valid: number | null }): number | null =>
    point.valid ? ((point.correct ?? 0) / point.valid) * 100 : null;

export const average = (values: number[]): number | null =>
    values.length ? values.reduce((sum, value) => sum + value, 0) / values.length : null;

export interface SubtestScore {
    subtest: string;
    accuracy: number;
}

/** Akurasi gabungan per subtes, dari yang terkuat. */
export function bySubtest(points: TrackerPoint[]): SubtestScore[] {
    const totals = new Map<string, { correct: number; valid: number }>();
    for (const section of points.flatMap((point) => point.sections ?? [])) {
        const total = totals.get(section.subtest) ?? { correct: 0, valid: 0 };
        total.correct += section.correct;
        total.valid += section.valid;
        totals.set(section.subtest, total);
    }
    return [...totals]
        .map(([subtest, total]) => ({ subtest, accuracy: accuracyOf(total) }))
        .filter((score): score is SubtestScore => score.accuracy !== null)
        .toSorted((a, b) => b.accuracy - a.accuracy);
}

export const periodOptions = [
    { value: '30', label: '30 hari terakhir' },
    { value: '90', label: '90 hari terakhir' },
    { value: '', label: 'Semua waktu' },
];
