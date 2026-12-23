<script setup lang="ts">
import TryoutDetailContainer from '@/feature/tryout/container/TryoutDetailContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';
import type { AttemptRow, OwnedContent, RoomSection } from '@/repository/exam/dto';

defineProps<{
    content: OwnedContent;
    sections: RoomSection[];
    attempts: AttemptRow[];
    downloadable: number | null;
    max_attempts: number;
}>();
</script>

<template>
    <StudentLayout :title="content.title"
        ><TryoutDetailContainer
            :content="content"
            :sections="sections"
            :attempts="attempts"
            :downloadable="downloadable"
            :max-attempts="max_attempts"
    /></StudentLayout>
</template>
