import { router } from '@inertiajs/vue3';
import { reactive, watch } from 'vue';

/** Filter tabel disimpan di query string, jadi pencarian dan halaman dikerjakan server. */
export function useListQuery<T extends Record<string, string>>(path: string, filters: T, only: string[]) {
    const query = reactive({ ...filters }) as T;
    let timer: ReturnType<typeof setTimeout> | undefined;

    function visit(page: number) {
        const data = Object.fromEntries(Object.entries({ ...query, page: String(page) }).filter(([, value]) => value));
        router.get(path, data, { only, preserveState: true, preserveScroll: true, replace: true });
    }

    watch(query, () => {
        clearTimeout(timer);
        timer = setTimeout(() => visit(1), 300);
    });

    return { query, goTo: visit };
}
