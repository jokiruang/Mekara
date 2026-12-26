<script setup lang="ts">
import { useTemplateRef } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import { useDialogMotion } from '@/hooks/use-dialog-motion';
import BrandLogo from './BrandLogo.vue';

defineProps<{ title: string; text: string }>();
const emit = defineEmits<{ close: [] }>();

const dialog = useTemplateRef<HTMLDialogElement>('dialog');
useDialogMotion(dialog, 'zoom');
</script>

<template>
    <dialog
        ref="dialog"
        :aria-label="title"
        class="neo-card m-auto w-[calc(100%-56px)] max-w-[380px] overflow-visible font-outfit text-gray-800 backdrop:bg-black/50"
        @cancel.prevent="emit('close')"
        @close="emit('close')"
        @click.self="emit('close')"
    >
        <button
            type="button"
            aria-label="Tutup"
            class="absolute -top-5 -right-5 flex size-10 items-center justify-center rounded-lg bg-red-500 text-white transition-colors duration-200 hover:bg-red-600"
            @click="emit('close')"
        >
            <AppIcon name="close" :size="24" />
        </button>
        <div class="flex flex-col items-center gap-10 px-6 py-8 text-center">
            <BrandLogo />
            <div class="flex flex-col items-center gap-4">
                <h2
                    class="rounded-lg border-r-4 border-b-4 border-gray-800 bg-blue-600 px-3 py-2 text-xl font-semibold text-white"
                >
                    {{ title }}
                </h2>
                <p class="max-w-[289px] text-gray-600">{{ text }}</p>
            </div>
            <div class="flex w-full flex-col gap-4"><slot /></div>
        </div>
    </dialog>
</template>
