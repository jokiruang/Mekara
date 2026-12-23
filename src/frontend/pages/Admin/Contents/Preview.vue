<script setup lang="ts">
import PreviewContainer from '@/feature/content/container/PreviewContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { PreviewContent } from '@/repository/content/dto';

defineProps<{ content: PreviewContent }>();
</script>

<template>
    <MainLayout section="Product & Sales" title="Tryout Management"><PreviewContainer :content="content" /></MainLayout>
</template>
