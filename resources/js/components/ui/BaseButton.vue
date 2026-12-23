<script setup lang="ts">
import ButtonIcon from './ButtonIcon.vue';

withDefaults(
    defineProps<{
        variant?: 'primary' | 'outline' | 'danger';
        icon?: string;
        busy?: boolean;
        disabled?: boolean;
        type?: 'button' | 'submit';
    }>(),
    { variant: 'primary', type: 'button', icon: undefined },
);

const variants = {
    primary: 'bg-blue-600 font-semibold text-white hover:bg-blue-700',
    outline: 'border border-gray-100 bg-white font-medium text-gray-800 hover:border-blue-500 hover:text-blue-600',
    danger: 'bg-red-500 font-semibold text-white hover:bg-red-600',
};
</script>

<template>
    <button
        data-wave
        :type="type"
        :disabled="disabled || busy"
        :aria-busy="busy"
        class="inline-flex min-h-[45px] min-w-[120px] items-center justify-center gap-2 rounded-md px-5 py-3 text-sm whitespace-nowrap motion-control disabled:cursor-not-allowed disabled:opacity-50"
        :class="variants[variant]"
    >
        <ButtonIcon :icon="icon" :busy="busy" :size="16" />
        <slot />
    </button>
</template>
