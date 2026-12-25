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
        :open-links="['/info/tentang']"
    >
        <NeoButton href="https://chat.whatsapp.com/I9yume60vZGEzCMGVPIKKB" external>Join Community</NeoButton>
        <ChatButton />
    </StatusPage>
</template>
