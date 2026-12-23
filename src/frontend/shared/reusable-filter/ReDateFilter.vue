<script setup lang="ts">
defineProps<{ label: string }>();
const model = defineModel<string>({ required: true });
</script>

<template>
    <label class="field col-span-2 flex w-full items-center gap-2 sm:w-[200px]">
        <span class="text-xs whitespace-nowrap text-gray-400">{{ label }}</span>
        <input v-model="model" type="date" class="min-w-0 flex-1 font-medium outline-none" />
    </label>
</template>
