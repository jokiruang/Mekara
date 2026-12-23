<script setup lang="ts">
import PerformanceContainer from '@/feature/performance/container/PerformanceContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';
import type { TrackerPoint } from '@/repository/exam/dto';

defineProps<{ points: TrackerPoint[] }>();
</script>

<template>
    <StudentLayout title="Performance Tracker"><PerformanceContainer :points="points" /></StudentLayout>
</template>
