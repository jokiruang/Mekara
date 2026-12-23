<script setup lang="ts">
import check from '@/assets/landing/check.svg';
</script>

<template>
    <li class="flex items-center gap-3">
        <span
            class="flex size-5 shrink-0 items-center justify-center rounded border-r border-b border-gray-800 bg-linear-to-b from-[#00e195] to-green-400"
            ><img :src="check" alt="" width="12" height="12"
        /></span>
        <slot />
    </li>
</template>
