import { post } from '@/lib/api';

const base = '/admin/superadmin/api';

export const inviteAdmin = (email: string, phone: string, reason: string) =>
    post(`${base}/invitations`, { email, phone, reason });
export const revokeInvitation = (id: number, reason: string) => post(`${base}/invitations/${id}/revoke`, { reason });
export const setAdminStatus = (id: number, status: 'active' | 'inactive', reason: string) =>
    post(`${base}/admins/${id}/status`, { status, reason });
