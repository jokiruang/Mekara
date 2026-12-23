<script setup lang="ts">
import type { Option } from '@/types';
import AppIcon from './AppIcon.vue';

defineProps<{ options: Option[]; placeholder?: string; label?: string; disabled?: boolean }>();
const model = defineModel<string>({ required: true });
</script>

<template>
    <span class="relative block w-full">
        <select
            v-model="model"
            :aria-label="label"
            :disabled="disabled"
            class="field appearance-none truncate pr-9"
            :class="{ 'font-medium': placeholder }"
        >
            <option v-if="placeholder" value="">{{ placeholder }}</option>
            <option v-for="option in options" :key="option.value" :value="option.value">{{ option.label }}</option>
        </select>
        <AppIcon name="chevron-down" :size="16" class="pointer-events-none absolute top-1/2 right-3 -translate-y-1/2" />
    </span>
</template>
