import { post } from '@/lib/api';

export const grantAccess = (email: string, target: 'product' | 'content', targetId: number, reason: string) =>
    post('/admin/api/access', { email, target, target_id: targetId, reason });
export const revokeAccess = (id: number, reason: string) => post(`/admin/api/access/${id}/revoke`, { reason });
