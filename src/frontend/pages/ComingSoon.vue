<script setup lang="ts">
import NeoButton from '@/components/ui/NeoButton.vue';
import StatusPage from '@/layout/StatusPage.vue';
import ChatButton from '@/shared/component/ChatButton.vue';
</script>

<template>
    <StatusPage
        lead="Website Mekara Sedang Dalam"
        highlight="Proses Pengembangan"
        text="Maaf temen temen, website Mekara masi dalam pengembangan, kita bakalan kasi pengalaman belajar SNBT dan TO terbaik buat kamu"
        :open-links="['/support', '/info/tentang']"
    >
        <NeoButton href="/" external>Kembali ke Beranda</NeoButton>
        <ChatButton />
    </StatusPage>
</template>
