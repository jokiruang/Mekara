<script setup lang="ts">
import { ref, useTemplateRef } from 'vue';
import { useTickle } from '@/hooks/use-tickle';

const props = withDefaults(defineProps<{ src: string; width: number; height: number; alt?: string }>(), { alt: '' });

const host = useTemplateRef<HTMLElement>('host');
const alive = ref(false);
useTickle(host, props.src, () => (alive.value = true));
</script>

<template>
    <div :role="alt ? 'img' : undefined" :aria-label="alt || undefined" :aria-hidden="alt ? undefined : true">
        <img v-if="!alive" :src="src" alt="" :width="width" :height="height" class="h-auto w-full" />
        <div v-show="alive" ref="host" />
    </div>
</template>
