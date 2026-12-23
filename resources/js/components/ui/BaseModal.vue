<script setup lang="ts">
import { useTemplateRef } from 'vue';
import { useDialogMotion } from '@/hooks/use-dialog-motion';

defineProps<{ title: string }>();
const emit = defineEmits<{ close: [] }>();

const dialog = useTemplateRef<HTMLDialogElement>('dialog');
useDialogMotion(dialog, 'zoom');
</script>

<template>
    <dialog
        ref="dialog"
        :aria-label="title"
        class="m-auto w-[calc(100%-32px)] max-w-lg rounded-lg p-5 sm:p-6 text-gray-800 backdrop:bg-black/50"
        @cancel.prevent="emit('close')"
        @close="emit('close')"
        @click.self="emit('close')"
    >
        <h2 class="text-base font-semibold">{{ title }}</h2>
        <slot />
    </dialog>
</template>
