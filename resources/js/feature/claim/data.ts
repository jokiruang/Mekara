import type { ClaimStatus } from '@/repository/claim/dto';
import type { Column, Option, Tone } from '@/types';

export const claimColumns: Column[] = [
    { key: 'code', label: 'ID' },
    { key: 'user', label: 'Nama' },
    { key: 'product', label: 'Produk' },
    { key: 'date', label: 'Tanggal' },
    { key: 'status', label: 'Status', align: 'center' },
];

export const statusLabel: Record<ClaimStatus, string> = {
    pending_review: 'Menunggu',
    approved: 'Valid',
    rejected: 'Ditolak',
};
export const statusTone: Record<ClaimStatus, Tone> = { pending_review: 'yellow', approved: 'blue', rejected: 'red' };
export const statusOptions: Option[] = Object.entries(statusLabel).map(([value, label]) => ({ value, label }));
