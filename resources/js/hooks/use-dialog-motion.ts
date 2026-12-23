import { type Ref, onMounted, onUnmounted } from 'vue';
import { clickOrigin } from '@/lib/motion';

/** Membuka dialog saat komponen dipasang, lalu memutar animasi keluar setelah komponen dilepas. */
export function useDialogMotion(dialog: Readonly<Ref<HTMLDialogElement | null>>, kind: 'zoom' | 'slide') {
    let element: HTMLDialogElement | null = null;
    let opener: Element | null = null;

    onMounted(() => {
        element = dialog.value;
        opener = document.activeElement;
        element?.showModal();
        const origin = clickOrigin();
        if (element && kind === 'zoom' && origin) {
            const box = element.getBoundingClientRect();
            element.style.transformOrigin = `${origin.x - box.left}px ${origin.y - box.top}px`;
        }
        element?.setAttribute('data-motion', `${kind}-enter`);
    });

    onUnmounted(() => {
        const leaving = element;
        if (!leaving) {
            return;
        }
        // Vue sudah melepas elemen ini. Dipasang lagi sebentar supaya animasi keluarnya terlihat.
        leaving.removeAttribute('open');
        leaving.inert = true;
        document.body.append(leaving);
        leaving.showModal();
        leaving.setAttribute('data-motion', `${kind}-leave`);
        void Promise.allSettled(leaving.getAnimations().map((animation) => animation.finished)).then(() => {
            leaving.remove();
            if (opener instanceof HTMLElement && opener.isConnected && document.activeElement === document.body) {
                opener.focus({ preventScroll: true });
            }
        });
    });
}
