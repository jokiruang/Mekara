import type { ProductForm, ProductStatus } from '@/repository/product/dto';
import type { Column, Option, Tone } from '@/types';

export const productColumns: Column[] = [
    { key: 'code', label: 'Kode' },
    { key: 'name', label: 'Nama Produk' },
    { key: 'kind', label: 'Jenis', align: 'center' },
    { key: 'series', label: 'Seri' },
    { key: 'items', label: 'Isi', align: 'center' },
    { key: 'price', label: 'Harga', align: 'center' },
    { key: 'status', label: 'Status', align: 'center' },
];

export const kindOptions: Option[] = [
    { value: 'single', label: 'Satuan' },
    { value: 'bundle', label: 'Paket' },
];
export const seriesLabel: Record<string, string> = {
    discovery: 'Discovery',
    practice: 'Practice',
    simulation: 'Simulation',
    focus: 'Focus',
    journey: 'Journey',
};
export const seriesOptions: Option[] = Object.entries(seriesLabel).map(([value, label]) => ({ value, label }));

export const statusLabel: Record<ProductStatus, string> = {
    draft: 'Draft',
    published: 'Active',
    unpublished: 'Non-Active',
    archived: 'Arsip',
};
export const statusTone: Record<ProductStatus, Tone> = {
    draft: 'gray',
    published: 'blue',
    unpublished: 'red',
    archived: 'yellow',
};
export const statusOptions: Option[] = Object.entries(statusLabel).map(([value, label]) => ({ value, label }));

export const emptyProduct = (): ProductForm => ({
    id: null,
    code: '',
    name: '',
    kind: 'single',
    series: 'practice',
    price_idr: 0,
    summary: '',
    description: '',
    banner_path: null,
    banner_url: null,
    status: 'draft',
    items: [],
});
