<script setup lang="ts">
import { computed } from 'vue';

const props = withDefaults(defineProps<{ name: string; size?: number }>(), { size: 20 });

const icons = import.meta.glob<string>('../../assets/icons/*.svg', {
    eager: true,
    query: '?url&no-inline',
    import: 'default',
});

// Ikon ini diekspor Figma tanpa ruang kosong di sekelilingnya.
const trimmed: Record<string, string> = { refresh: '67%', save: '75%', delete: '75%', download: '75%' };

const style = computed(() => {
    const mask = `url("${icons[`../../assets/icons/${props.name}.svg`]}") center / ${trimmed[props.name] ?? '100%'} no-repeat`;
    return { width: `${props.size}px`, height: `${props.size}px`, mask, WebkitMask: mask };
});
</script>

<template>
    <span aria-hidden="true" class="inline-block shrink-0 bg-current" :style="style" />
</template>
