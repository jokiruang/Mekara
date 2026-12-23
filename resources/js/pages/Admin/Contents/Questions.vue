<script setup lang="ts">
import QuestionContainer from '@/feature/content/container/QuestionContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { EditorContent } from '@/repository/content/dto';

defineProps<{ content: EditorContent }>();
</script>

<template>
    <MainLayout section="Product & Sales" title="Tryout Management">
        <QuestionContainer :key="content.id" :content="content" />
    </MainLayout>
</template>
