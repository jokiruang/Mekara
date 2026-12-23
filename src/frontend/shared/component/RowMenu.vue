<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, useTemplateRef } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import type { RowAction } from '@/types';

defineProps<{ actions: RowAction[]; label: string }>();

const open = ref(false);
const position = ref({ top: '0px', left: '0px', transformOrigin: 'top right' });
const trigger = useTemplateRef<HTMLButtonElement>('trigger');
const menu = useTemplateRef<HTMLDivElement>('menu');

function close() {
    open.value = false;
    document.removeEventListener('pointerdown', outside);
    window.removeEventListener('scroll', close, true);
}

function outside(event: PointerEvent) {
    const target = event.target as Node;
    if (!menu.value?.contains(target) && !trigger.value?.contains(target)) {
        close();
    }
}

async function toggle() {
    if (open.value) {
        close();
        return;
    }
    const box = trigger.value?.getBoundingClientRect();
    if (!box) {
        return;
    }
    open.value = true;
    await nextTick();
    const height = menu.value?.offsetHeight ?? 0;
    const below = box.bottom + 4 + height < window.innerHeight;
    position.value = {
        top: `${below ? box.bottom + 4 : Math.max(8, box.top - height - 4)}px`,
        left: `${Math.max(8, box.right - 200)}px`,
        transformOrigin: below ? 'top right' : 'bottom right',
    };
    menu.value?.querySelector('button')?.focus();
    document.addEventListener('pointerdown', outside);
    window.addEventListener('scroll', close, true);
}

function choose(action: RowAction) {
    close();
    action.run();
}

onBeforeUnmount(close);
</script>

<template>
    <button
        ref="trigger"
        type="button"
        :aria-label="label"
        :aria-expanded="open"
        class="inline-flex rounded-md p-1 transition-colors duration-200 hover:bg-gray-50 pointer-coarse:p-2.5"
        @click="toggle"
    >
        <AppIcon name="more-vert" />
    </button>
    <Teleport to="body">
        <Transition name="slide-down">
            <div
                v-if="open"
                ref="menu"
                :style="position"
                class="fixed z-40 w-[200px] rounded-lg border border-gray-100 bg-white p-1 shadow-lg"
                @keydown.esc="close"
            >
                <button
                    v-for="action in actions"
                    :key="action.label"
                    type="button"
                    class="flex w-full items-center gap-2 rounded-md px-3 py-2 text-left font-medium transition-colors duration-200 pointer-coarse:py-3 hover:bg-gray-50"
                    :class="action.danger ? 'text-red-500' : 'text-gray-600'"
                    @click="choose(action)"
                >
                    <AppIcon :name="action.icon" :size="16" />
                    {{ action.label }}
                </button>
            </div>
        </Transition>
    </Teleport>
</template>
