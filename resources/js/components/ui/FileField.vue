<script setup lang="ts">
import { ref } from 'vue';

defineProps<{ label: string; accept: string; hint?: string; busy?: boolean }>();
const emit = defineEmits<{ pick: [file: File] }>();
const name = ref('');

function pick(event: Event) {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    if (file) {
        name.value = file.name;
        emit('pick', file);
    }
    input.value = '';
}
</script>

<template>
    <div class="flex flex-col gap-2">
        <span class="font-medium">{{ label }}</span>
        <label
            class="flex cursor-pointer items-center gap-3 rounded-md border border-gray-100 p-3 focus-within:border-blue-500"
        >
            <span class="rounded-md border border-gray-100 bg-gray-50 px-2 py-1 text-xs font-medium whitespace-nowrap"
                >Choose File</span
            >
            <span class="min-w-0 truncate">{{ busy ? 'Mengunggah...' : name || 'No file chosen' }}</span>
            <input type="file" :accept="accept" :aria-label="label" class="sr-only" :disabled="busy" @change="pick" />
        </label>
        <span v-if="hint" class="text-xs text-gray-400">{{ hint }}</span>
        <slot />
    </div>
</template>
