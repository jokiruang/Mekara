<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue';

defineProps<{ label?: string; panelClass?: string }>();
const open = ref(false);
const root = useTemplateRef<HTMLDivElement>('root');

function onOutside(event: Event) {
    if (!root.value?.contains(event.target as Node)) {
        open.value = false;
    }
}
onMounted(() => document.addEventListener('pointerdown', onOutside));
onBeforeUnmount(() => document.removeEventListener('pointerdown', onOutside));
</script>

<template>
    <div
        ref="root"
        class="relative"
        @keydown.esc="open = false"
        @focusout="$event.relatedTarget && onOutside({ target: $event.relatedTarget } as unknown as Event)"
    >
        <button type="button" :aria-label="label" :aria-expanded="open" class="flex items-center" @click="open = !open">
            <slot name="trigger" :open="open" />
        </button>
        <Transition name="slide-down">
            <div v-if="open" class="absolute z-30" :class="panelClass" @click="open = false"><slot /></div>
        </Transition>
    </div>
</template>
