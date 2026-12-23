<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import AppIcon from './AppIcon.vue';
import ButtonIcon from './ButtonIcon.vue';

defineOptions({ inheritAttrs: false });
withDefaults(
    defineProps<{
        variant?: 'blue' | 'yellow' | 'white' | 'red';
        href?: string;
        external?: boolean;
        icon?: string;
        busy?: boolean;
        disabled?: boolean;
        type?: 'button' | 'submit';
    }>(),
    { variant: 'blue', type: 'button', href: undefined, icon: undefined },
);

const variants = {
    blue: 'border-r-2 border-b-2 border-gray-800 bg-blue-600 text-white hover:bg-blue-700',
    yellow: 'border-r-2 border-b-2 border-gray-800 bg-yellow-200 text-gray-800 hover:bg-yellow-300',
    white: 'border border-r-2 border-b-2 border-gray-800 bg-white text-gray-800 hover:bg-gray-50',
    red: 'border border-r-2 border-b-2 border-red-500 bg-white text-red-500 hover:bg-red-50',
};
const base =
    'inline-flex min-h-[45px] items-center justify-center gap-2 rounded-lg px-5 py-3 text-sm font-semibold motion-control';
</script>

<template>
    <a
        v-if="href && external"
        v-bind="$attrs"
        data-wave
        :href="href"
        :target="href.startsWith('http') ? '_blank' : undefined"
        rel="noopener"
        :class="[base, variants[variant]]"
    >
        <AppIcon v-if="icon" :name="icon" /><slot />
    </a>
    <Link v-else-if="href" v-bind="$attrs" data-wave :href="href" :class="[base, variants[variant]]">
        <AppIcon v-if="icon" :name="icon" /><slot />
    </Link>
    <button
        v-else
        v-bind="$attrs"
        data-wave
        :type="type"
        :disabled="disabled || busy"
        :aria-busy="busy"
        class="disabled:cursor-not-allowed disabled:opacity-50"
        :class="[base, variants[variant]]"
    >
        <ButtonIcon :icon="icon" :busy="busy" /><slot />
    </button>
</template>
