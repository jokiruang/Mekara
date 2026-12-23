import { computed, ref } from 'vue';

/** Panel detail dengan tombol sebelumnya dan berikutnya di dalam satu halaman tabel. */
export function useSidePanel<T>(items: () => T[]) {
    const index = ref<number | null>(null);
    const current = computed(() => (index.value === null ? null : (items()[index.value] ?? null)));

    return {
        current,
        hasPrevious: computed(() => (index.value ?? 0) > 0),
        hasNext: computed(() => index.value !== null && index.value < items().length - 1),
        open: (at: number) => (index.value = at),
        close: () => (index.value = null),
        move: (step: number) => {
            if (index.value !== null) {
                index.value += step;
            }
        },
    };
}
