import { categoryLabel } from '@/lib/subtest';
import { seriesName, seriesOrder } from '@/layout/studentData';
import type { StoreProduct } from '@/repository/store/dto';

export const seriesTabs = [
    { value: '', label: 'Semua' },
    ...seriesOrder.map((value) => ({ value, label: seriesName(value), icon: `series-${value}` })),
];

export const sortOptions = [
    { value: 'termurah', label: 'Termurah' },
    { value: 'termahal', label: 'Termahal' },
    { value: 'nama', label: 'Nama A-Z' },
];

/** Isi paket dihitung dari datanya. Akses klaim gratis tidak termasuk unduh materi. */
export function benefits(product: StoreProduct): string[] {
    const counts = Object.keys(categoryLabel)
        .map((category) => ({
            category,
            count: product.items.filter((item) => item.category === category).length,
        }))
        .filter(({ count }) => count > 0)
        .map(({ category, count }) => `${count} ${categoryLabel[category]} Tryout`);
    const always = ['Pembahasan lengkap', '5× pengerjaan per tryout', 'Performance tracker'];
    return product.price_idr > 0 ? [...counts, ...always, 'Download soal'] : [...counts, ...always];
}
