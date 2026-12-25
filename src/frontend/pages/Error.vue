<script setup lang="ts">
import { computed } from 'vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { usePopup } from '@/hooks/use-popup';
import StatusPage from '@/layout/StatusPage.vue';
import ChatButton from '@/shared/component/ChatButton.vue';

const props = defineProps<{ error: { status: number; message: string } }>();
const popup = usePopup();
const copy: Record<number, { lead: string; highlight: string; text?: string }> = {
    401: { lead: 'Sesi kamu habis,', highlight: 'login lagi, ya', text: 'Masuk lagi dengan akun Google kamu.' },
    403: { lead: 'Halaman ini', highlight: 'tidak bisa dibuka' },
    404: {
        lead: 'Halaman Tidak Ditemukan',
        highlight: '404',
        text: 'Ups, sepertinya kamu nyasar ke halaman yang belum ada. Coba cek lagi URL-nya atau balik ke beranda. Kalau butuh bantuan, chat Minka saja.',
    },
    429: {
        lead: 'Pelan-pelan, ya',
        highlight: 'Coba sebentar lagi',
        text: 'Terlalu banyak permintaan dalam waktu singkat.',
    },
};
const content = computed(
    () => copy[props.error.status] ?? { lead: 'Ada yang tidak beres', highlight: `Kode ${props.error.status}` },
);
</script>

<template>
    <StatusPage :lead="content.lead" :highlight="content.highlight" :text="content.text ?? error.message">
        <NeoButton v-if="error.status === 401" @click="popup.open('masuk')">Masuk</NeoButton>
        <NeoButton v-else href="/" external>Kembali ke Beranda</NeoButton>
        <ChatButton />
    </StatusPage>
</template>
