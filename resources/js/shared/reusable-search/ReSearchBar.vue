<script setup lang="ts">
import AppIcon from '@/components/ui/AppIcon.vue';

defineProps<{ placeholder: string }>();
const model = defineModel<string>({ required: true });
</script>

<template>
    <label class="field flex col-span-2 min-w-[220px] flex-1 items-center gap-2 focus-within:border-blue-500">
        <AppIcon name="search" class="text-gray-600" />
        <input
            v-model="model"
            type="search"
            :aria-label="placeholder"
            :placeholder="placeholder"
            maxlength="100"
            class="w-full min-w-0 font-medium outline-none placeholder:text-gray-600"
        />
    </label>
</template>
