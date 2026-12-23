<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import StatusPage from '@/layout/StatusPage.vue';
import ChatButton from '@/shared/component/ChatButton.vue';

const page = usePage();
</script>

<template>
    <StatusPage
        lead="Pemeliharaan Sistem Sementara"
        highlight="MAINTENANCE"
        text="Lagi ada pembaruan sistem dan bank soal biar makin lancar. Coba balik lagi beberapa saat lagi ya. Kalau mendesak, kabari Minka."
        :open-links="[]"
    >
        <!-- Tanpa nomor WhatsApp, tautannya jatuh ke /support yang ikut ditutup saat maintenance. -->
        <ChatButton v-if="page.props.whatsapp" />
    </StatusPage>
</template>
