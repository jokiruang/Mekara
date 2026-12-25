<script setup lang="ts">
import AppIcon from '@/components/ui/AppIcon.vue';

defineProps<{ icon: string; name: string; note: string; href: string }>();
</script>

<template>
    <a
        :href="href"
        target="_blank"
        rel="noopener"
        data-wave
        class="flex items-center gap-3 rounded-lg border border-r-2 border-b-2 border-gray-800 px-4 py-2 text-left transition-colors duration-200 hover:bg-gray-50"
    >
        <img :src="icon" alt="" width="24" height="24" />
        <span class="flex-1">
            <span class="block font-medium">{{ name }}</span>
            <span class="block text-xs text-gray-600">{{ note }}</span>
        </span>
        <AppIcon name="open-in-new" />
    </a>
</template>
