import type { AdminRow } from '@/repository/admin/dto';
import type { Column, Option, Tone } from '@/types';

export const adminColumns: Column[] = [
    { key: 'code', label: 'ID' },
    { key: 'name', label: 'Nama' },
    { key: 'email', label: 'Email' },
    { key: 'phone', label: 'Kontak', align: 'center' },
    { key: 'role', label: 'Role', align: 'center' },
    { key: 'status', label: 'Status', align: 'center' },
];
export const roleLabel: Record<AdminRow['role'], string> = {
    admin: 'Admin',
    SuperAdmin: 'Super Admin',
    undangan: 'Admin',
};
export const statusLabel: Record<AdminRow['status'], string> = {
    active: 'Active',
    suspended: 'Suspended',
    inactive: 'Non-Active',
    invited: 'Diundang',
};
export const statusTone: Record<AdminRow['status'], Tone> = {
    active: 'blue',
    suspended: 'red',
    inactive: 'red',
    invited: 'yellow',
};
export const statusOptions: Option[] = Object.entries(statusLabel).map(([value, label]) => ({ value, label }));
