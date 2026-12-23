<script setup lang="ts">
import BaseSelect from '@/components/ui/BaseSelect.vue';
import type { Option } from '@/types';

defineProps<{ label: string; options: Option[] }>();
const model = defineModel<string>({ required: true });
</script>

<template>
    <div class="w-full sm:w-[200px]">
        <BaseSelect v-model="model" :label="label" :placeholder="label" :options="options" />
    </div>
</template>
