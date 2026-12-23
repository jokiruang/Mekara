import { post } from '@/lib/api';

export const setMaintenance = (enable: boolean, reason: string) =>
    post('/admin/superadmin/api/maintenance', { enable, reason });

export const setComingSoon = (enable: boolean, reason: string) =>
    post('/admin/superadmin/api/coming-soon', { enable, reason });
