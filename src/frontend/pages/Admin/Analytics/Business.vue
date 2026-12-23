<script setup lang="ts">
import BusinessContainer from '@/feature/analytics/container/BusinessContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { BusinessData } from '@/repository/analytics/dto';

defineProps<{ data: BusinessData; period: string }>();
</script>

<template>
    <MainLayout section="Overview" title="Business Analytics"
        ><BusinessContainer :data="data" :period="period"
    /></MainLayout>
</template>
