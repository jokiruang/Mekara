import { post } from '@/lib/api';

const base = '/admin/superadmin/api/transactions';

export const recheckPayment = (id: number) => post(`${base}/${id}/recheck`);
export const refundPayment = (id: number, amount: number, reason: string, reference: string, key: string) =>
    post(`${base}/${id}/refund`, { amount, reason, reference }, { 'Idempotency-Key': key });
export const importFees = (rows: { invoice: string; fee: number }[]) => post(`${base}/fees`, { rows });
export const requestExport = (
    kind: 'transactions' | 'users',
    format: 'xlsx' | 'csv',
    reason: string,
    filters: Record<string, string>,
) => post<{ url: string }>('/admin/superadmin/api/exports', { kind, format, reason, filters });
