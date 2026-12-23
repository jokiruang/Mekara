import type { PaymentStatus } from '@/repository/transaction/dto';
import type { Column, Option, Tone } from '@/types';

export const transactionColumns: Column[] = [
    { key: 'invoice', label: 'Invoice' },
    { key: 'user', label: 'Nama' },
    { key: 'product', label: 'Produk' },
    { key: 'amount', label: 'Nominal' },
    { key: 'date', label: 'Tanggal' },
    { key: 'status', label: 'Status', align: 'center' },
];

export const statusLabel: Record<PaymentStatus, string> = {
    pending: 'Pending',
    paid: 'Paid',
    expired: 'Expired',
    failed: 'Failed',
    refund_pending: 'Refund diproses',
    refunded: 'Refunded',
    partial_refund: 'Refund sebagian',
};
export const statusTone: Record<PaymentStatus, Tone> = {
    pending: 'yellow',
    paid: 'blue',
    expired: 'gray',
    failed: 'red',
    refund_pending: 'yellow',
    refunded: 'red',
    partial_refund: 'red',
};
export const statusOptions: Option[] = Object.entries(statusLabel).map(([value, label]) => ({ value, label }));
export const accessLabel = {
    none: 'Belum ada',
    granted: 'Sudah diberikan',
    processing: 'Sedang diproses',
    revoked: 'Dicabut',
};
