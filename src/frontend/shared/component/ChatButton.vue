<script setup lang="ts">
import whatsapp from '@/assets/landing/whatsapp.svg';
import NeoButton from '@/components/ui/NeoButton.vue';
import { useWhatsapp } from '@/hooks/use-whatsapp';

const chat = useWhatsapp();
</script>

<template>
    <NeoButton :href="chat" external variant="white"
        ><img :src="whatsapp" alt="" width="20" height="20" />Chat Minka</NeoButton
    >
</template>
