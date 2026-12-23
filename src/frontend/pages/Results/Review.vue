<script setup lang="ts">
import ReviewContainer from '@/feature/result/container/ReviewContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';
import type { ReviewSection } from '@/repository/exam/dto';

defineProps<{
    attempt: { id: number; content_id: number; title: string; attempt_no: number };
    sections: ReviewSection[];
}>();
</script>

<template>
    <StudentLayout title="Pembahasan"><ReviewContainer :attempt="attempt" :sections="sections" /></StudentLayout>
</template>
