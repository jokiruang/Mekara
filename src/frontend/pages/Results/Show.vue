<script setup lang="ts">
import ResultContainer from '@/feature/result/container/ResultContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';
import type { ExamResult } from '@/repository/exam/dto';

defineProps<{ result: ExamResult }>();
</script>

<template>
    <StudentLayout title="Hasil Tryout"><ResultContainer :result="result" /></StudentLayout>
</template>
