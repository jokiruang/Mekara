import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

/** Tautan chat Service Center, atau popup kontak bila nomornya belum diatur. */
export function useWhatsapp(message = 'Halo Minka, aku butuh bantuan.') {
    const page = usePage();
    return computed(() =>
        page.props.whatsapp
            ? `https://wa.me/${page.props.whatsapp}?text=${encodeURIComponent(message)}`
            : '?popup=hubungi',
    );
}
