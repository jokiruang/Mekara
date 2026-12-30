<script setup lang="ts">
import PreviewContainer from '@/feature/content/container/PreviewContainer.vue';
import type { PreviewContent } from '@/repository/content/dto';

defineProps<{ content: PreviewContent }>();
</script>

<template>
    <div class="min-h-dvh bg-white font-outfit"><PreviewContainer :content="content" /></div>
</template>
