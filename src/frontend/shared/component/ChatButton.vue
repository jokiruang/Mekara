<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import whatsapp from '@/assets/landing/whatsapp.svg';
import NeoButton from '@/components/ui/NeoButton.vue';
import { usePopup } from '@/hooks/use-popup';
import { useWhatsapp } from '@/hooks/use-whatsapp';

const page = usePage();
const popup = usePopup();
const chat = useWhatsapp();
</script>

<template>
    <NeoButton v-if="page.props.whatsapp" :href="chat" external variant="white"
        ><img :src="whatsapp" alt="" width="20" height="20" />Chat Minka</NeoButton
    >
    <NeoButton v-else variant="white" icon="support" @click="popup.open('hubungi')">Hubungi Kami</NeoButton>
</template>
