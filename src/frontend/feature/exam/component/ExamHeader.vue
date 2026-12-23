<script setup lang="ts">
import { computed } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import BrandLogo from '@/shared/component/BrandLogo.vue';

const props = defineProps<{
    remaining: number | null;
    canFinish: boolean;
    saveState?: 'saved' | 'saving' | 'offline';
}>();
const emit = defineEmits<{ finish: [] }>();

const clock = computed(() => {
    const total = props.remaining ?? 0;
    return [Math.floor(total / 3600), Math.floor(total / 60) % 60, total % 60]
        .map((part) => String(part).padStart(2, '0'))
        .join(':');
});
const states = {
    saved: { text: 'Tersimpan', tone: 'text-green-600' },
    saving: { text: 'Menyimpan...', tone: 'text-gray-600' },
    offline: { text: 'Koneksi terputus', tone: 'text-red-500' },
};
</script>

<template>
    <header class="sticky top-0 z-20 border-b-2 border-gray-100 bg-white">
        <div class="page flex min-h-[72px] flex-wrap items-center justify-between gap-3 py-3">
            <BrandLogo class="hidden! sm:flex!" />
            <div class="flex flex-1 items-center justify-end gap-3">
                <p
                    v-if="saveState"
                    role="status"
                    class="text-xs font-medium sm:text-sm"
                    :class="states[saveState].tone"
                >
                    {{ states[saveState].text }}
                </p>
                <p
                    v-if="remaining !== null"
                    role="timer"
                    class="flex h-10 items-center gap-2 rounded-lg bg-red-50 px-3 font-medium tabular-nums"
                >
                    <AppIcon name="history" /><span class="hidden sm:inline">Sisa Waktu:</span>
                    <span class="font-semibold text-red-500">{{ clock }}</span>
                </p>
                <NeoButton v-if="canFinish" variant="red" class="min-h-10! px-4! py-2!" @click="emit('finish')"
                    >Selesaikan<span class="hidden sm:inline">Subtes</span></NeoButton
                >
            </div>
        </div>
    </header>
</template>
