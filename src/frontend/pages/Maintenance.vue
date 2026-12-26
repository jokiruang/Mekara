<script setup lang="ts">
import StatusPage from '@/layout/StatusPage.vue';
import ChatButton from '@/shared/component/ChatButton.vue';
</script>

<template>
    <StatusPage
        lead="Pemeliharaan Sistem Sementara"
        highlight="MAINTENANCE"
        text="Lagi ada pembaruan sistem dan bank soal biar makin lancar. Coba balik lagi beberapa saat lagi ya. Kalau mendesak, kabari Minka."
        :open-links="[]"
    >
        <ChatButton />
    </StatusPage>
</template>
