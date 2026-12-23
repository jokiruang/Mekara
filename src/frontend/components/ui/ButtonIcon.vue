<script setup lang="ts">
import AppIcon from './AppIcon.vue';

withDefaults(defineProps<{ icon?: string; busy?: boolean; size?: number }>(), { size: 20, icon: undefined });
</script>

<template>
    <span v-if="busy && icon" class="spinner" :style="{ width: `${size}px`, height: `${size}px` }" />
    <AppIcon v-else-if="icon" :name="icon" :size="size" />
    <Transition v-else name="grow">
        <span v-if="busy" class="spinner size-4" />
    </Transition>
</template>
