<script setup lang="ts">
import NeoButton from '@/components/ui/NeoButton.vue';
import InfoContainer from '@/feature/info/container/InfoContainer.vue';
import { infoPages } from '@/feature/info/data';
import StudentLayout from '@/layout/StudentLayout.vue';

defineProps<{ topic: string; closed: boolean }>();
</script>

<template>
    <StudentLayout footer="full" :bare="closed" :open-links="closed ? ['/info/tentang'] : undefined">
        <InfoContainer :info="infoPages[topic]" />
        <div v-if="closed" class="page max-w-[800px]! pb-14">
            <NeoButton href="/" variant="white">Kembali</NeoButton>
        </div>
    </StudentLayout>
</template>
