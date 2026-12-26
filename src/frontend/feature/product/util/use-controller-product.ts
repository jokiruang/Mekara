import { router } from '@inertiajs/vue3';
import { ref } from 'vue';
import { useListQuery } from '@/hooks/use-list-query';
import { changeProduct } from '@/repository/product/action';
import type { ProductChange, ProductRow } from '@/repository/product/dto';
import type { ApiResult, RowAction } from '@/types';

export function useControllerProduct(filters: Record<string, string>) {
    const { query, goTo } = useListQuery('/admin/superadmin/products', filters, ['products']);
    const problems = ref<string[]>([]);
    const archiving = ref<ProductRow | null>(null);

    function done(result: ApiResult) {
        archiving.value = null;
        problems.value = result.problems;
        if (result.ok) {
            router.reload({ only: ['products'] });
        }
    }

    function actions(row: ProductRow): RowAction[] {
        const run = (change: ProductChange) => () => void changeProduct(row.id, change).then(done);
        const duplicate = { label: 'Duplikat', icon: 'copy', run: run('duplicate') };
        if (row.status === 'archived') {
            return [{ label: 'Batal arsip', icon: 'unarchive', run: run('unarchive') }, duplicate];
        }
        return [
            { label: 'Edit', icon: 'edit', run: () => router.visit(`/admin/superadmin/products/${row.id}/edit`) },
            row.status === 'published'
                ? { label: 'Nonaktifkan', icon: 'close', run: run('unpublish') }
                : { label: 'Terbitkan', icon: 'check', run: run('publish') },
            duplicate,
            { label: 'Arsipkan', icon: 'archive', danger: true, run: () => (archiving.value = row) },
        ];
    }

    return {
        query,
        goTo,
        problems,
        archiving,
        actions,
        done,
        archive: () => changeProduct(archiving.value?.id ?? 0, 'archive'),
    };
}
