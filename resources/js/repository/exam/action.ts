import { getJson, post } from '@/lib/api';
import type { AnswerDraft, Room } from './dto';

const attempt = (id: number) => `/api/attempts/${id}`;

export const startAttempt = (content_id: number) => post('/api/attempts', { content_id });
export const fetchRoom = (id: number) => getJson<Room>(attempt(id));
export const saveAnswers = (id: number, answers: AnswerDraft[]) => post(`${attempt(id)}/answers`, { answers });
export const openSection = (id: number, section: number) => post(`${attempt(id)}/sections/${section}/open`);
export const finishSection = (id: number, section: number) => post(`${attempt(id)}/sections/${section}/finish`);
export const takeOver = (id: number) => post(`${attempt(id)}/takeover`);
export const toggleFavorite = (question: number) => post<{ favorite: boolean }>(`/api/favorites/${question}`);
export const reportQuestion = (question: number, kind: string, note: string) =>
    post(`/api/questions/${question}/report`, { kind, note });
