<script setup lang="ts">
import ContentFormContainer from '@/feature/content/container/ContentFormContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { ContentInfo } from '@/repository/content/dto';

defineProps<{ content: ContentInfo | null }>();
</script>

<template>
    <MainLayout section="Product & Sales" title="Tryout Management"
        ><ContentFormContainer :content="content"
    /></MainLayout>
</template>
