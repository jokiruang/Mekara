<script setup lang="ts">
withDefaults(
    defineProps<{ lead: string; highlight: string; tone?: 'yellow' | 'blue'; size?: 'lg' | 'md'; light?: boolean }>(),
    { tone: 'yellow', size: 'md' },
);
</script>

<template>
    <component
        :is="size === 'lg' ? 'h2' : 'h1'"
        class="flex w-fit flex-col gap-2 leading-[1.2] font-semibold"
        :class="[size === 'lg' ? 'text-4xl sm:text-[60px]' : 'text-[26px] sm:text-[32px]', { 'text-white': light }]"
    >
        <span>{{ lead }}</span>
        <span
            class="w-fit rounded-xl border-r-4 border-b-4 px-5 py-2"
            :class="[
                light ? 'border-white' : 'border-gray-800',
                tone === 'blue' ? 'bg-blue-600 text-white' : 'bg-yellow-200 text-gray-800',
                { 'sm:px-6 sm:py-3': size === 'lg' },
            ]"
            >{{ highlight }}</span
        >
    </component>
</template>
