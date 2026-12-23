import type { Column, Option } from '@/types';

export const logColumns: Column[] = [
    { key: 'date', label: 'Waktu' },
    { key: 'actor', label: 'Pelaku' },
    { key: 'action', label: 'Aksi' },
    { key: 'subject', label: 'Objek' },
    { key: 'reason', label: 'Alasan' },
    { key: 'ip', label: 'IP' },
];
export const areaOptions: Option[] = [
    { value: 'auth', label: 'Login dan sesi' },
    { value: 'content', label: 'Bank soal' },
    { value: 'question', label: 'Soal' },
    { value: 'report', label: 'Laporan soal' },
    { value: 'product', label: 'Produk' },
    { value: 'claim', label: 'Klaim gratis' },
    { value: 'access', label: 'Akses' },
    { value: 'payment', label: 'Pembayaran' },
    { value: 'data', label: 'Export data' },
    { value: 'user', label: 'User' },
    { value: 'admin', label: 'Admin' },
    { value: 'maintenance', label: 'Maintenance' },
    { value: 'coming_soon', label: 'Coming Soon' },
];
