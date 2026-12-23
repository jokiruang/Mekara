<script setup lang="ts">
import { watchEffect } from 'vue';
import { type Inline, loadMath, renderMath } from '@/lib/rich-text';

const props = defineProps<{ parts: Inline[] }>();

watchEffect(() => {
    if (props.parts.some((part) => part.kind === 'math')) {
        loadMath();
    }
});
</script>

<template>
    <template v-for="(part, index) in parts" :key="index">
        <!-- Aman: isinya keluaran KaTeX dengan trust mati, bukan HTML dari penulis soal. -->
        <span v-if="part.kind === 'math' && renderMath" v-html="renderMath(part.value)" />
        <template v-else>{{ part.value }}</template>
    </template>
</template>
