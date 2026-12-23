<script setup lang="ts">
import ContentContainer from '@/feature/content/container/ContentContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { ContentRow } from '@/repository/content/dto';
import type { Paged } from '@/types';

defineProps<{ contents: Paged<ContentRow>; filters: Record<string, string> }>();
</script>

<template>
    <MainLayout section="Product & Sales" title="Tryout Management">
        <ContentContainer :contents="contents" :filters="filters" />
    </MainLayout>
</template>
