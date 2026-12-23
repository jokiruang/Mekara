<script setup lang="ts">
defineProps<{ value: number; label: string }>();
</script>

<template>
    <div
        role="progressbar"
        :aria-label="label"
        :aria-valuenow="Math.round(value)"
        aria-valuemin="0"
        aria-valuemax="100"
        class="h-3 overflow-hidden rounded-full bg-gray-50"
    >
        <div class="h-full rounded-full motion-bar bg-yellow-200" :style="{ width: `${Math.min(100, value)}%` }" />
    </div>
</template>
