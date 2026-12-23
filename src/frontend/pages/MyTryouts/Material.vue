<script setup lang="ts">
import MaterialContainer from '@/feature/tryout/container/MaterialContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';
import type { ReviewSection } from '@/repository/exam/dto';

defineProps<{ title: string; sections: ReviewSection[]; back: string }>();
</script>

<template>
    <StudentLayout :title="`Materi ${title}`"
        ><MaterialContainer :title="title" :sections="sections" :back="back"
    /></StudentLayout>
</template>
