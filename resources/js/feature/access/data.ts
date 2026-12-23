import type { AccessSource } from '@/repository/access/dto';
import type { Column, Option } from '@/types';

export const accessColumns: Column[] = [
    { key: 'user', label: 'Siswa' },
    { key: 'content', label: 'Konten' },
    { key: 'source', label: 'Sumber', align: 'center' },
    { key: 'date', label: 'Diberikan' },
    { key: 'status', label: 'Status', align: 'center' },
];
export const sourceLabel: Record<AccessSource, string> = {
    purchase: 'Pembelian',
    claim: 'Klaim gratis',
    manual: 'Manual',
};
export const sourceOptions: Option[] = Object.entries(sourceLabel).map(([value, label]) => ({ value, label }));
export const statusOptions: Option[] = [
    { value: 'active', label: 'Aktif' },
    { value: 'revoked', label: 'Dicabut' },
];
