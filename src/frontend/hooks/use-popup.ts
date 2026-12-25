import { ref } from 'vue';

export type PopupName = 'masuk' | 'hubungi' | 'bantuan' | 'keluar';

const names: string[] = ['masuk', 'hubungi', 'bantuan', 'keluar'];
const active = ref<PopupName | null>(null);

/** Popup situs siswa. Hanya satu yang terbuka, dan dipasang oleh StudentLayout. */
export function usePopup() {
    return {
        active,
        open: (name: PopupName) => (active.value = name),
        close: () => (active.value = null),
        /** Tautan lama seperti `/support` membuka popup lewat `?popup=bantuan`. */
        openFrom(url: string) {
            const name = new URLSearchParams(url.split('#')[0].split('?')[1]).get('popup') ?? '';
            active.value = names.includes(name) ? (name as PopupName) : null;
        },
    };
}
