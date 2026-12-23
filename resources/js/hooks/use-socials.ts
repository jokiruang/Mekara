import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import instagram from '@/assets/landing/instagram.svg';
import threads from '@/assets/landing/threads.svg';
import tiktok from '@/assets/landing/tiktok.svg';
import twitter from '@/assets/landing/twitter.svg';
import whatsapp from '@/assets/landing/whatsapp-mono.svg';
import { useWhatsapp } from './use-whatsapp';

/** Akun resmi Mekara. WhatsApp hanya ada bila nomornya sudah diatur di server. */
export function useSocials() {
    const page = usePage();
    const chat = useWhatsapp();
    return computed(() => [
        { name: 'Instagram', href: 'https://www.instagram.com/mekarasnbt', icon: instagram },
        { name: 'TikTok', href: 'https://www.tiktok.com/@mekarasnbt', icon: tiktok },
        ...(page.props.whatsapp ? [{ name: 'WhatsApp', href: chat.value, icon: whatsapp }] : []),
        { name: 'Twitter', href: 'https://x.com/mekarasnbt', icon: twitter },
        { name: 'Threads', href: 'https://www.threads.net/@mekarasnbt', icon: threads },
    ]);
}
