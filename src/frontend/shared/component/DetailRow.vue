<script setup lang="ts">
defineProps<{ label: string }>();
</script>

<template>
    <div class="flex items-start gap-4">
        <dt class="w-32 shrink-0 text-gray-600 sm:w-[184px]">{{ label }}</dt>
        <dd class="min-w-0 flex-1 font-medium break-words"><slot /></dd>
    </div>
</template>
