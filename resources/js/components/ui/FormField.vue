<script setup lang="ts">
defineProps<{ label: string; hint?: string }>();
</script>

<template>
    <label class="flex min-w-0 flex-1 flex-col gap-2">
        <span class="font-medium text-gray-800">{{ label }}</span>
        <slot />
        <span v-if="hint" class="text-xs text-gray-400">{{ hint }}</span>
    </label>
</template>
