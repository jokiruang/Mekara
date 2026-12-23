import { nextTick, onBeforeUnmount, onMounted, type ShallowRef } from 'vue';

const parts = '.earL, .earR, .ear, .tail, .tassel, .pawL, .pawR, .paw, .book';
const heart = 'M0 7C-14-3-8-14 0-7 8-14 14-3 0 7Z';

/** Bagian yang tersentuh bereaksi sekali: tangan terangkat, bagian lain bergoyang di porosnya. */
function twitch(part: SVGGElement) {
    if (part.dataset.busy) return;
    part.dataset.busy = '1';
    const isPaw = /^paw[LR]$/.test(part.classList[0]);
    const size = part.classList.contains('book') ? 3 : part.classList.contains('tassel') ? 26 : 13;
    const frames = isPaw
        ? { translate: ['0 0', '0 -26px', '0 -6px', '0 -20px', '0 0'] }
        : { rotate: ['0deg', `${size}deg`, `${-size * 0.7}deg`, `${size * 0.4}deg`, '0deg'] };
    part.animate(frames, { duration: 620, easing: 'ease-in-out' }).onfinish = () => delete part.dataset.busy;
}

/**
 * Memuat maskot SVG ke `host` supaya bagian tubuhnya bisa bereaksi saat digelitik kursor atau disentuh.
 * Dipasang di shadow root karena SVG-nya membawa CSS sendiri.
 */
export function useTickle(host: Readonly<ShallowRef<HTMLElement | null>>, src: string, onReady: () => void) {
    let svg: SVGSVGElement | null = null;
    let motions: Animation[] = [];
    let level = 0;
    let lean = 0;
    let leanGoal = 0;
    let frame = 0;
    let lastHeart = 0;
    let last: { x: number; y: number } | null = null;
    let gone = false;

    const find = (selector: string) => svg?.querySelector<SVGGElement>(selector);

    function popHeart(time: number) {
        if (!svg || time - lastHeart < 260) return;
        lastHeart = time;
        const { width } = svg.viewBox.baseVal;
        const unit = width / 477;
        const x = width * (0.3 + Math.random() * 0.45);
        const y = svg.viewBox.baseVal.height * 0.3;
        const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
        path.setAttribute('d', heart);
        path.setAttribute('fill', '#FD5C7A');
        path.setAttribute('pointer-events', 'none');
        svg.append(path);
        const at = (rise: number, scale: number) =>
            `translate(${x + Math.sin(rise * 5) * 10 * unit}px, ${y - rise * 90 * unit}px) scale(${scale * unit})`;
        path.animate(
            [
                { transform: at(0, 0), opacity: 1 },
                { transform: at(0.4, 1.4), opacity: 1 },
                { transform: at(1, 1), opacity: 0 },
            ],
            { duration: 1100, easing: 'ease-out' },
        ).onfinish = () => path.remove();
    }

    function draw(time: number) {
        if (!svg) return;
        level *= 0.975;
        lean += (leanGoal - lean) * 0.12;
        const resting = level < 0.01 && Math.abs(lean - leanGoal) < 0.01;
        if (resting) level = 0;

        for (const motion of motions) motion.updatePlaybackRate(1 + level * 1.8);
        svg.style.rotate = `${Math.sin(time / 38) * level * 1.6}deg`;
        find('.head')?.style.setProperty('rotate', `${lean * 2}deg`);
        find('.mouth')?.style.setProperty('scale', `${1 + level * 0.14}`);
        find('.blush')?.style.setProperty('opacity', `${Math.min(0.75, level * 1.1)}`);
        if (level > 0.55) popHeart(time);

        frame = resting ? 0 : requestAnimationFrame(draw);
    }

    function wake() {
        frame ||= requestAnimationFrame(draw);
    }

    function onMove(event: PointerEvent) {
        if (!host.value) return;
        const box = host.value.getBoundingClientRect();
        const distance = last ? Math.hypot(event.clientX - last.x, event.clientY - last.y) : 0;
        last = { x: event.clientX, y: event.clientY };
        level = Math.min(1, level + distance / (box.width * 2.2));
        leanGoal = Math.max(-1, Math.min(1, ((event.clientX - box.left) / box.width - 0.5) * 2.4));
        wake();
    }

    function onOver(event: Event) {
        const part = (event.target as Element).closest<SVGGElement>(parts);
        if (part) twitch(part);
    }

    function onLeave() {
        last = null;
        leanGoal = 0;
        wake();
    }

    function onPoke(event: Event) {
        level = Math.min(1, level + 0.6);
        onOver(event);
        svg?.animate(
            { transform: ['none', 'scale(1.04, .94)', 'translateY(-6%) scale(.98, 1.03)', 'scale(1.03, .96)', 'none'] },
            { duration: 460, easing: 'ease-out' },
        );
        wake();
    }

    onMounted(async () => {
        if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
        const response = await fetch(src).catch(() => null);
        if (!response?.ok || !host.value) return;
        const markup = await response.text();
        if (gone) return;

        const root = host.value.shadowRoot ?? host.value.attachShadow({ mode: 'open' });
        root.innerHTML = markup;
        svg = root.querySelector('svg');
        if (!svg) return;
        svg.style.cssText = 'display:block;width:100%;height:auto;transform-origin:50% 95%';
        // Animasi CSS baru ada setelah SVG-nya tampil.
        onReady();
        await nextTick();
        motions = svg.getAnimations({ subtree: true });
        svg.addEventListener('pointermove', onMove);
        svg.addEventListener('pointerover', onOver);
        svg.addEventListener('pointerleave', onLeave);
        svg.addEventListener('pointerdown', onPoke);
    });
    onBeforeUnmount(() => {
        gone = true;
        cancelAnimationFrame(frame);
    });
}
