import type { ReviewQuestion } from '@/repository/exam/dto';

export type ReviewState = 'benar' | 'salah' | 'kosong' | 'batal';

export const stateLabel: Record<ReviewState, string> = {
    benar: 'benar',
    salah: 'salah',
    kosong: 'kosong',
    batal: 'dibatalkan',
};

export function stateOf(question: ReviewQuestion): ReviewState {
    if (question.excluded) {
        return 'batal';
    }
    if (question.answer === null) {
        return 'kosong';
    }
    return question.is_correct ? 'benar' : 'salah';
}
