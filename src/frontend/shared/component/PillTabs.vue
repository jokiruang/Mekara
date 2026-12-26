<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, useTemplateRef, watch } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';

defineProps<{ options: { value: string; label: string; icon?: string }[]; label: string }>();
const model = defineModel<string>({ required: true });

const root = useTemplateRef<HTMLDivElement>('root');
const thumb = ref<{ transform: string; width: string } | null>(null);
let observer: ResizeObserver | null = null;

function place() {
    const active = root.value?.querySelector<HTMLElement>('[aria-pressed="true"]');
    thumb.value = active ? { transform: `translateX(${active.offsetLeft}px)`, width: `${active.offsetWidth}px` } : null;
    return active;
}
watch(model, async () => {
    await nextTick();
    const active = place();
    root.value?.scrollTo({
        left: (active?.offsetLeft ?? 0) - (root.value.clientWidth - (active?.offsetWidth ?? 0)) / 2,
        behavior: 'smooth',
    });
});
onMounted(() => {
    observer = new ResizeObserver(place);
    if (root.value) {
        observer.observe(root.value);
    }
});
onBeforeUnmount(() => observer?.disconnect());
</script>

<template>
    <div
        ref="root"
        role="group"
        :aria-label="label"
        class="relative isolate -mx-4 flex gap-3 overflow-x-auto px-4 pb-1 lg:gap-4"
    >
        <span
            v-if="thumb"
            aria-hidden="true"
            class="pointer-events-none absolute top-0 left-0 z-10 h-[43px] rounded-full border-r-2 border-b-2 border-gray-800 bg-blue-600 transition-[transform,width] duration-300 ease-in-out"
            :style="thumb"
        />
        <button
            v-for="option in options"
            :key="option.value"
            type="button"
            :aria-pressed="model === option.value"
            class="flex h-[43px] flex-1 items-center justify-center gap-2 rounded-full px-5 border border-r-2 border-b-2 border-gray-400 text-base font-medium whitespace-nowrap transition-colors duration-300"
            :class="model === option.value ? 'bg-white text-white' : 'bg-white hover:bg-gray-50'"
            @click="model = option.value"
        >
            <span class="relative z-20 flex items-center gap-2"
                ><AppIcon v-if="option.icon" :name="option.icon" />{{ option.label }}</span
            >
        </button>
    </div>
</template>
