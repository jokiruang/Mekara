<script setup lang="ts">
import { useTemplateRef } from 'vue';
import { useDialogMotion } from '@/hooks/use-dialog-motion';
import AppIcon from './AppIcon.vue';

defineProps<{ title: string; subtitle: string; hasPrevious?: boolean; hasNext?: boolean }>();
const emit = defineEmits<{ close: []; previous: []; next: [] }>();

const dialog = useTemplateRef<HTMLDialogElement>('dialog');
useDialogMotion(dialog, 'slide');
</script>

<template>
    <dialog
        ref="dialog"
        :aria-label="title"
        class="mt-5 mr-0 mb-0 ml-auto h-[calc(100dvh-20px)] max-h-none w-[calc(100%-24px)] max-w-150 overflow-visible border-l border-gray-100 bg-white text-gray-800 backdrop:bg-gray-800/90"
        @cancel.prevent="emit('close')"
        @close="emit('close')"
        @click.self="emit('close')"
    >
        <button
            type="button"
            aria-label="Tutup"
            class="absolute -top-5 -left-5 flex size-10 items-center justify-center rounded-lg bg-red-500 text-white hover:bg-red-600"
            @click="emit('close')"
        >
            <AppIcon name="close" :size="16" />
        </button>
        <div class="flex h-full flex-col gap-6 overflow-y-auto p-5">
            <div class="flex items-center gap-3">
                <button
                    type="button"
                    aria-label="Sebelumnya"
                    :disabled="!hasPrevious"
                    class="disabled:opacity-30"
                    @click="emit('previous')"
                >
                    <AppIcon name="chevron-right" class="rotate-180" />
                </button>
                <div class="min-w-0 flex-1 text-center">
                    <h2 class="truncate text-base font-semibold">{{ title }}</h2>
                    <p class="text-xs font-medium text-gray-600">{{ subtitle }}</p>
                </div>
                <button
                    type="button"
                    aria-label="Berikutnya"
                    :disabled="!hasNext"
                    class="disabled:opacity-30"
                    @click="emit('next')"
                >
                    <AppIcon name="chevron-right" />
                </button>
            </div>
            <slot />
        </div>
    </dialog>
</template>
