import { onBeforeUnmount, onMounted, ref, type ShallowRef } from 'vue';

/**
 * Menulis kemajuan scroll (0 sampai 1) ke variabel CSS `--p` di `section`.
 * Di layar lebar section ditahan di layar selama di-scroll. Di layar kecil kemajuan mengikuti posisi `list`.
 */
export function useScrollProgress(
    section: Readonly<ShallowRef<HTMLElement | null>>,
    list: Readonly<ShallowRef<HTMLElement | null>>,
    stage: { width: number; height: number },
) {
    const pinned = ref(true);
    let current = 0;
    let frame = 0;

    const wide = window.matchMedia('(min-width: 64rem)');
    const calm = window.matchMedia('(prefers-reduced-motion: reduce)');

    function target() {
        if (!section.value || !list.value || calm.matches) return 1;
        const view = window.innerHeight;
        const box = (pinned.value ? section : list).value!.getBoundingClientRect();
        const progress = pinned.value ? -box.top / (box.height - view) : (view * 0.7 - box.top) / box.height;
        return Math.min(1, Math.max(0, progress));
    }

    function draw() {
        const goal = target();
        current = Math.abs(goal - current) < 0.001 ? goal : current + (goal - current) * 0.18;
        section.value?.style.setProperty('--p', current.toFixed(4));
        frame = current === goal ? 0 : requestAnimationFrame(draw);
    }

    function schedule() {
        frame ||= requestAnimationFrame(draw);
    }

    function measure() {
        pinned.value = wide.matches;
        const scale = Math.min(
            document.documentElement.clientWidth / stage.width,
            window.innerHeight / stage.height,
            1.25,
        );
        section.value?.style.setProperty('--stage', scale.toFixed(4));
        schedule();
    }

    onMounted(() => {
        measure();
        window.addEventListener('scroll', schedule, { passive: true });
        window.addEventListener('resize', measure);
        calm.addEventListener('change', schedule);
    });
    onBeforeUnmount(() => {
        cancelAnimationFrame(frame);
        window.removeEventListener('scroll', schedule);
        window.removeEventListener('resize', measure);
        calm.removeEventListener('change', schedule);
    });

    return { pinned };
}
