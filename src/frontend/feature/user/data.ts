import type { AccountStatus } from '@/repository/user/dto';
import type { Column, Option, Tone } from '@/types';

export const userColumns: Column[] = [
    { key: 'code', label: 'ID' },
    { key: 'name', label: 'Nama' },
    { key: 'email', label: 'Email' },
    { key: 'school', label: 'Sekolah', align: 'center' },
    { key: 'domicile', label: 'Domisili', align: 'center' },
    { key: 'source', label: 'Sumber', align: 'center' },
    { key: 'status', label: 'Status', align: 'center' },
];
export const sourceLabel: Record<string, string> = {
    instagram: 'Instagram',
    tiktok: 'TikTok',
    whatsapp: 'WhatsApp',
    threads: 'Threads',
    twitter: 'Twitter (X)',
    sekolah: 'Sekolah',
    teman: 'Teman',
    lainnya: 'Lainnya',
};
export const sourceOptions: Option[] = Object.entries(sourceLabel).map(([value, label]) => ({ value, label }));
export const statusLabel: Record<AccountStatus, string> = {
    active: 'Active',
    suspended: 'Suspended',
    inactive: 'Non-Active',
};
export const statusTone: Record<AccountStatus, Tone> = { active: 'blue', suspended: 'red', inactive: 'red' };
export const statusOptions: Option[] = Object.entries(statusLabel).map(([value, label]) => ({ value, label }));
