<script setup lang="ts">
import { computed } from 'vue';

const props = defineProps<{ items: { label: string; value: number }[]; format: (value: number) => string }>();

const colors = [
    'var(--color-blue-600)',
    'var(--color-green-400)',
    'var(--color-yellow-300)',
    'var(--color-purple-600)',
    'var(--color-orange-400)',
    'var(--color-red-400)',
];
const max = computed(() => Math.max(1, ...props.items.map((item) => item.value)));
</script>

<template>
    <ul class="flex flex-col gap-4 text-xs font-medium">
        <li v-for="(item, index) in items" :key="item.label" class="flex items-center gap-5">
            <span class="w-28 shrink-0 truncate sm:w-[139px]" :title="item.label">{{ item.label }}</span>
            <span class="h-2 min-w-0 flex-1 overflow-hidden rounded-full bg-blue-50">
                <span
                    class="motion-bar block h-full min-w-px rounded-full"
                    :style="{ width: `${(item.value / max) * 100}%`, background: colors[index % colors.length] }"
                />
            </span>
            <span class="w-20 shrink-0 text-right font-semibold">{{ format(item.value) }}</span>
        </li>
        <li v-if="items.length === 0" class="py-6 text-center text-gray-400">Belum ada data.</li>
    </ul>
</template>
