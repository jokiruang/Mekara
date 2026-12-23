<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

defineProps<{ href: string; openLinks?: string[] }>();
</script>

<template>
    <span v-if="openLinks && !openLinks.includes(href)" class="text-gray-100"><slot /></span>
    <a v-else-if="href.includes('#')" :href="href" class="hover:text-blue-600"><slot /></a>
    <Link v-else :href="href" class="hover:text-blue-600"><slot /></Link>
</template>
