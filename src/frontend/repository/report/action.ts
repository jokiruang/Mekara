import { post } from '@/lib/api';
import type { ReportStatus } from './dto';

export const updateReport = (id: number, status: ReportStatus, note: string) =>
    post(`/admin/api/reports/${id}`, { status, note });
export const correctKey = (questionId: number, key: string, reason: string) =>
    post(`/admin/api/questions/${questionId}/correct-key`, { key, reason });
export const excludeQuestion = (questionId: number, reason: string) =>
    post(`/admin/api/questions/${questionId}/exclude`, { reason });
