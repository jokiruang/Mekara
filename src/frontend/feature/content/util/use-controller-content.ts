import { router } from '@inertiajs/vue3';
import { ref } from 'vue';
import { useListQuery } from '@/hooks/use-list-query';
import {
    archiveContent,
    bulkRemove,
    bulkSummary,
    duplicateContent,
    reviseContent,
    unarchiveContent,
} from '@/repository/content/action';
import type { BulkSummary, ContentRow } from '@/repository/content/dto';
import type { ApiResult, RowAction } from '@/types';

export function useControllerContent(filters: Record<string, string>) {
    const { query, goTo } = useListQuery('/admin/contents', filters, ['contents']);
    const selected = ref<number[]>([]);
    const problems = ref<string[]>([]);
    const archiving = ref<ContentRow | null>(null);
    const removing = ref<number[]>([]);
    const removal = ref<BulkSummary | null>(null);

    function refresh(result: ApiResult) {
        problems.value = result.problems;
        if (result.ok) {
            selected.value = [];
            router.reload({ only: ['contents'] });
        }
    }

    async function edit(row: ContentRow) {
        if (row.status === 'ready' && !row.revising) {
            const result = await reviseContent(row.id);
            if (!result.ok) {
                problems.value = result.problems;
                return;
            }
        }
        router.visit(`/admin/contents/${row.id}/questions`);
    }

    async function askRemoval(ids: number[]) {
        removing.value = ids;
        const result = await bulkSummary(ids);
        problems.value = result.problems;
        removal.value = result.data ?? null;
    }

    function actions(row: ContentRow): RowAction[] {
        const preview = { label: 'Preview', icon: 'eye', run: () => router.visit(`/admin/contents/${row.id}/preview`) };
        const duplicate = { label: 'Duplikat', icon: 'copy', run: () => void duplicateContent(row.id).then(refresh) };
        const remove = { label: 'Hapus', icon: 'delete', danger: true, run: () => void askRemoval([row.id]) };
        if (row.status === 'archived') {
            return [
                { label: 'Batal arsip', icon: 'unarchive', run: () => void unarchiveContent(row.id).then(refresh) },
                preview,
                duplicate,
                remove,
            ];
        }
        return [
            {
                label: row.status === 'ready' ? 'Edit (versi baru)' : 'Kelola soal',
                icon: 'edit',
                run: () => void edit(row),
            },
            preview,
            duplicate,
            { label: 'Arsipkan', icon: 'archive', danger: true, run: () => (archiving.value = row) },
            remove,
        ];
    }

    function done(result: ApiResult) {
        archiving.value = null;
        removal.value = null;
        refresh(result);
    }

    return {
        query,
        goTo,
        selected,
        problems,
        archiving,
        removal,
        actions,
        askRemoval,
        done,
        archive: () => archiveContent(archiving.value?.id ?? 0),
        remove: (reason: string) => bulkRemove(removing.value, reason),
    };
}
