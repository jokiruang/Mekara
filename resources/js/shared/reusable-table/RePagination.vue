<script setup lang="ts">
import { computed } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';

const props = defineProps<{ page: number; perPage: number; total: number }>();
const emit = defineEmits<{ page: [page: number] }>();

const from = computed(() => (props.total === 0 ? 0 : (props.page - 1) * props.perPage + 1));
const to = computed(() => Math.min(props.page * props.perPage, props.total));
const button =
    'flex rounded border border-gray-100 p-1 text-gray-800 transition-colors duration-200 hover:border-blue-500 hover:text-blue-600 pointer-coarse:p-2.5 disabled:cursor-not-allowed disabled:opacity-40';
</script>

<template>
    <div class="mt-6 flex items-center justify-between gap-4 text-xs font-medium text-gray-600">
        <p>Menampilkan {{ from }}–{{ to }} dari {{ total }} data</p>
        <nav aria-label="Halaman" class="flex items-center gap-3">
            <button
                type="button"
                aria-label="Halaman sebelumnya"
                :disabled="page <= 1"
                :class="button"
                @click="emit('page', page - 1)"
            >
                <AppIcon name="chevron-right" :size="16" class="rotate-180" />
            </button>
            <span>{{ String(page).padStart(2, '0') }}</span>
            <button
                type="button"
                aria-label="Halaman berikutnya"
                :disabled="to >= total"
                :class="button"
                @click="emit('page', page + 1)"
            >
                <AppIcon name="chevron-right" :size="16" />
            </button>
        </nav>
    </div>
</template>
