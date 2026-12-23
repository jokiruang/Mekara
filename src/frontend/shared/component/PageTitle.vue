<script setup lang="ts">
defineProps<{ title: string; subtitle: string }>();
</script>

<template>
    <div class="mb-6 flex flex-wrap items-center justify-between gap-4">
        <div class="min-w-0 flex-1 basis-60">
            <h1 class="text-2xl sm:text-[28px] leading-[1.2] font-semibold tracking-[-0.005em]">{{ title }}</h1>
            <p class="mt-2 text-gray-600">{{ subtitle }}</p>
        </div>
        <div class="flex flex-wrap items-center gap-3"><slot /></div>
    </div>
</template>
