import { router } from '@inertiajs/vue3';
import { onBeforeUnmount, ref } from 'vue';

/** Bernilai true selama data halaman yang sama dimuat ulang, misalnya saat filter atau pindah halaman tabel. */
export function useNavigating() {
    const navigating = ref(false);
    const stops = [
        router.on('start', (event) => {
            const { method, url } = event.detail.visit;
            navigating.value = method === 'get' && url.pathname === window.location.pathname;
        }),
        router.on('finish', () => (navigating.value = false)),
    ];
    onBeforeUnmount(() => stops.forEach((stop) => stop()));
    return navigating;
}
