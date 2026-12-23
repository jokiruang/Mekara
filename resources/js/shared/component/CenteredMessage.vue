<script setup lang="ts">
import HighlightTitle from './HighlightTitle.vue';

defineProps<{ lead: string; highlight: string; text: string }>();
</script>

<template>
    <div class="page flex flex-col items-center gap-6 py-16 text-center">
        <slot name="top" />
        <HighlightTitle :lead="lead" :highlight="highlight" class="items-center" />
        <p class="max-w-[437px] text-base font-medium text-gray-600">{{ text }}</p>
        <slot />
    </div>
</template>
