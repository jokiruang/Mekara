import type { ReportStatus } from '@/repository/report/dto';
import type { Column, Option, Tone } from '@/types';

export const reportColumns: Column[] = [
    { key: 'content', label: 'Soal' },
    { key: 'kind', label: 'Jenis laporan' },
    { key: 'note', label: 'Catatan siswa' },
    { key: 'date', label: 'Tanggal' },
    { key: 'status', label: 'Status', align: 'center' },
];
export const kindLabel: Record<string, string> = {
    kunci_salah: 'Kunci jawaban salah',
    soal_salah: 'Soal salah atau ambigu',
    pembahasan_salah: 'Pembahasan salah',
    gambar: 'Gambar bermasalah',
    lainnya: 'Lainnya',
};
export const kindOptions: Option[] = Object.entries(kindLabel).map(([value, label]) => ({ value, label }));
export const statusLabel: Record<ReportStatus, string> = {
    pending: 'Baru',
    in_review: 'Diperiksa',
    resolved: 'Selesai',
    rejected: 'Ditolak',
};
export const statusTone: Record<ReportStatus, Tone> = {
    pending: 'yellow',
    in_review: 'gray',
    resolved: 'blue',
    rejected: 'red',
};
export const statusOptions: Option[] = Object.entries(statusLabel).map(([value, label]) => ({ value, label }));
