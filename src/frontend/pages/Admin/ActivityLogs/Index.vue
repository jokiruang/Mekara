<script setup lang="ts">
import ActivityLogContainer from '@/feature/activity-log/container/ActivityLogContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { ActivityLogRow } from '@/repository/activity-log/dto';
import type { Paged } from '@/types';

defineProps<{ logs: Paged<ActivityLogRow>; filters: Record<string, string> }>();
</script>

<template>
    <MainLayout section="System Management" title="Activity Logs"
        ><ActivityLogContainer :logs="logs" :filters="filters"
    /></MainLayout>
</template>
