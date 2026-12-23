import { getJson, post } from '@/lib/api';
import type { UserDetail } from './dto';

export const fetchUser = (id: number) => getJson<UserDetail>(`/admin/superadmin/api/users/${id}`);
export const setUserStatus = (id: number, status: 'active' | 'suspended', reason: string) =>
    post(`/admin/superadmin/api/users/${id}/status`, { status, reason });
export const deleteUser = (id: number, reason: string) => post(`/admin/superadmin/api/users/${id}/delete`, { reason });
