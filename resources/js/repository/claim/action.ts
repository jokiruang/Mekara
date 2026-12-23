import { post } from '@/lib/api';

export const approveClaim = (id: number) => post(`/admin/api/claims/${id}/approve`);
export const rejectClaim = (id: number, reason: string) => post(`/admin/api/claims/${id}/reject`, { reason });
