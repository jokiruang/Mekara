const ORIGIN_LIFETIME = 400;
let lastClick = { x: 0, y: 0, at: -ORIGIN_LIFETIME };

const reduced = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;

/** Titik klik terakhir, dipakai supaya modal membesar dari tombol yang ditekan. */
export function clickOrigin(): { x: number; y: number } | null {
    return performance.now() - lastClick.at < ORIGIN_LIFETIME ? lastClick : null;
}

function wave(target: HTMLElement) {
    const style = getComputedStyle(target);
    const isPlain = ['rgb(255, 255, 255)', 'rgba(0, 0, 0, 0)'].includes(style.backgroundColor);
    const color = isPlain ? 'var(--color-blue-500)' : style.backgroundColor;
    const tint = (percent: number) => `color-mix(in srgb, ${color} ${percent}%, transparent)`;
    target.animate([{ boxShadow: `0 0 0 0 ${tint(50)}` }, { boxShadow: `0 0 0 6px ${tint(0)}` }], {
        duration: 400,
        easing: 'cubic-bezier(0.08, 0.82, 0.17, 1)',
    });
}

export function setupMotion() {
    document.addEventListener(
        'click',
        (event) => {
            const target = event.target as Element;
            // Klik lewat keyboard tidak punya koordinat, jadi pakai tengah elemennya.
            const box = target.getBoundingClientRect();
            lastClick = {
                x: event.clientX || box.left + box.width / 2,
                y: event.clientY || box.top + box.height / 2,
                at: performance.now(),
            };
            const button = target.closest<HTMLElement>('[data-wave]:not(:disabled), input[type="checkbox"]');
            if (button && !reduced()) {
                wave(button);
            }
        },
        true,
    );
}
