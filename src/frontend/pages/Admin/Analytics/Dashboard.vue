<script setup lang="ts">
import DashboardContainer from '@/feature/analytics/container/DashboardContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { DashboardData } from '@/repository/analytics/dto';

defineProps<{ data: DashboardData }>();
</script>

<template>
    <MainLayout section="Overview" title="Dashboard"><DashboardContainer :data="data" /></MainLayout>
</template>
