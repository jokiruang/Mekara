<script setup lang="ts">
defineProps<{ title: string; subtitle: string }>();
</script>

<template>
    <section class="card">
        <div class="mb-6 flex items-start justify-between gap-4">
            <div>
                <h2 class="card-title">{{ title }}</h2>
                <p class="text-xs font-medium text-gray-600">{{ subtitle }}</p>
            </div>
            <slot name="action" />
        </div>
        <slot />
    </section>
</template>
