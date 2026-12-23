<script setup lang="ts">
import AppIcon from './AppIcon.vue';

withDefaults(
    defineProps<{
        icon: string;
        label: string;
        tone?: 'blue' | 'red' | 'plain';
        size?: 'sm' | 'lg';
        disabled?: boolean;
    }>(),
    { tone: 'plain', size: 'sm' },
);

const tones = {
    blue: 'bg-blue-600 text-white hover:bg-blue-700',
    red: 'bg-red-500 text-white hover:bg-red-600',
    plain: 'border border-gray-100 bg-white text-gray-800 hover:bg-gray-50',
};
</script>

<template>
    <button
        data-wave
        type="button"
        :aria-label="label"
        :title="label"
        :disabled="disabled"
        class="inline-flex shrink-0 items-center justify-center rounded-md motion-control disabled:cursor-not-allowed disabled:opacity-40"
        :class="[tones[tone], size === 'lg' ? 'size-11' : 'size-7 pointer-coarse:size-9']"
    >
        <AppIcon :name="icon" :size="size === 'lg' ? 20 : 16" />
    </button>
</template>
