<script setup lang="ts">
import type { Tone } from '@/types';

defineProps<{ tone: Tone }>();

const tones: Record<Tone, string> = {
    blue: 'bg-blue-50 text-blue-600',
    gray: 'bg-gray-50 text-gray-600',
    yellow: 'bg-yellow-50 text-yellow-600',
    red: 'bg-red-50 text-red-500',
};
</script>

<template>
    <span
        class="inline-block rounded-lg transition-colors duration-200 px-3 py-1 text-xs font-medium whitespace-nowrap"
        :class="tones[tone]"
        ><slot
    /></span>
</template>
