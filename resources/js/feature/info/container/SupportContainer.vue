<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import whatsapp from '@/assets/landing/whatsapp.svg';
import NeoButton from '@/components/ui/NeoButton.vue';
import { useWhatsapp } from '@/hooks/use-whatsapp';
import CenteredMessage from '@/shared/component/CenteredMessage.vue';

const page = usePage();
const chat = useWhatsapp();
</script>

<template>
    <CenteredMessage
        lead="Ada kendala?"
        highlight="Chat Minka aja!"
        text="Service Center Mekara membantu lewat WhatsApp. Sertakan email akun dan nomor transaksi kalau kendalanya soal pembayaran."
    >
        <NeoButton v-if="page.props.whatsapp" :href="chat" external variant="white"
            ><img :src="whatsapp" alt="" width="20" height="20" />Chat Service Center</NeoButton
        >
        <p v-else class="rounded-lg bg-yellow-50 px-4 py-3 font-medium">Nomor Service Center segera tersedia.</p>
        <a href="/#faq" class="text-base font-medium text-blue-600 underline">Lihat pertanyaan umum</a>
    </CenteredMessage>
</template>
