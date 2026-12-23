<script setup lang="ts">
import type { InfoPage } from '../data';

defineProps<{ info: InfoPage }>();
</script>

<template>
    <article class="page flex max-w-[800px]! flex-col gap-8 py-14">
        <h1 class="text-[32px] leading-tight font-semibold">{{ info.title }}</h1>
        <section v-for="section in info.sections" :key="section.heading">
            <h2 class="page-title">{{ section.heading }}</h2>
            <p class="mt-2 text-base text-gray-600">{{ section.text }}</p>
        </section>
    </article>
</template>
