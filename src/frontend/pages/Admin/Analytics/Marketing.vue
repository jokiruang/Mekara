<script setup lang="ts">
import MarketingContainer from '@/feature/analytics/container/MarketingContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { MarketingData } from '@/repository/analytics/dto';

defineProps<{ data: MarketingData; period: string }>();
</script>

<template>
    <MainLayout section="Overview" title="Marketing Analytics"
        ><MarketingContainer :data="data" :period="period"
    /></MainLayout>
</template>
