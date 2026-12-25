<script setup lang="ts">
import PerformanceContainer from '@/feature/performance/container/PerformanceContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';
import type { TrackerPoint } from '@/repository/exam/dto';

defineProps<{ points: TrackerPoint[] }>();
</script>

<template>
    <StudentLayout><PerformanceContainer :points="points" /></StudentLayout>
</template>
