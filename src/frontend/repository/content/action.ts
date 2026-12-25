import { getJson, post, upload } from '@/lib/api';
import type { BulkSummary, ContentInfo, ImportPreview, Question } from './dto';

const base = '/admin/api/contents';

export const createContent = (info: ContentInfo) => post(base, info);
export const updateContent = (id: number, info: ContentInfo) => post(`${base}/${id}`, info);
export const markReady = (id: number) => post(`${base}/${id}/ready`);
export const duplicateContent = (id: number) => post(`${base}/${id}/duplicate`);
export const archiveContent = (id: number) => post(`${base}/${id}/archive`);
export const unarchiveContent = (id: number) => post(`${base}/${id}/unarchive`);
export const reviseContent = (id: number) => post(`${base}/${id}/revise`);

export const bulkSummary = (ids: number[]) => post<BulkSummary>(`${base}/bulk/summary`, { ids });
export const bulkRemove = (ids: number[], reason: string) => post(`${base}/bulk`, { ids, reason });

export const fetchQuestion = (contentId: number, id: number) =>
    getJson<Question>(`${base}/${contentId}/questions/${id}`);
export const saveQuestion = (contentId: number, sectionId: number, id: number | null, question: Question) =>
    post<{ complete: boolean }>(`${base}/${contentId}/questions`, { section_id: sectionId, id, question });
export const deleteQuestions = (contentId: number, ids: number[]) =>
    post(`${base}/${contentId}/questions/delete`, { ids });

export function uploadImage(file: File) {
    const body = new FormData();
    body.append('file', file);
    return upload<{ path: string; url: string }>('/admin/api/media', body);
}

export function previewImport(contentId: number, file: File) {
    const body = new FormData();
    body.append('file', file);
    return upload<ImportPreview>(`${base}/${contentId}/imports`, body);
}
export const confirmImport = (batchId: number) => post(`/admin/api/imports/${batchId}/confirm`);
