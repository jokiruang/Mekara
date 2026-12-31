<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { computed } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import BaseSelect from '@/components/ui/BaseSelect.vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import BrandLogo from '@/shared/component/BrandLogo.vue';
import type { Option } from '@/types';

const props = defineProps<{ options: Option[]; minutes: number }>();
const subtest = defineModel<string>('subtest', { required: true });
const reveal = defineModel<boolean>('reveal', { required: true });

const clock = computed(() =>
    [Math.floor(props.minutes / 60), props.minutes % 60, 0].map((part) => String(part).padStart(2, '0')).join(':'),
);

function leave() {
    if (window.history.length > 1) {
        window.history.back();
    } else {
        router.visit('/admin/contents');
    }
}
</script>

<template>
    <header class="sticky top-0 z-20 border-b-2 border-gray-100 bg-white">
        <div class="page flex min-h-[72px] flex-wrap items-center justify-between gap-3 py-3">
            <BrandLogo class="hidden! lg:flex!" />
            <div class="flex flex-1 flex-wrap items-center justify-end gap-3">
                <div class="w-full sm:w-64"><BaseSelect v-model="subtest" :options="options" label="Subtes" /></div>
                <label class="flex items-center gap-2 font-medium">
                    <input v-model="reveal" type="checkbox" class="size-4 accent-blue-600" />Kunci dan pembahasan
                </label>
                <p class="flex h-10 items-center gap-2 rounded-lg bg-red-50 px-3 font-medium tabular-nums">
                    <AppIcon name="history" /><span class="hidden sm:inline">Sisa Waktu:</span>
                    <span class="font-semibold text-red-500">{{ clock }}</span>
                </p>
                <NeoButton variant="red" class="min-h-10! px-4! py-2!" @click="leave">Tutup Preview</NeoButton>
            </div>
        </div>
    </header>
</template>
