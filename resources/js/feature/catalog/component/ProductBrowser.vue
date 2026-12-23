<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import BaseSelect from '@/components/ui/BaseSelect.vue';
import { seriesName } from '@/layout/studentData';
import type { StoreProduct } from '@/repository/store/dto';
import PillTabs from '@/shared/component/PillTabs.vue';
import { seriesTabs, sortOptions } from '../data';
import ProductCard from './ProductCard.vue';

const props = defineProps<{ products: StoreProduct[]; initialSeries?: string; empty: string }>();
const perPage = 9;
const search = ref('');
const series = ref(props.initialSeries ?? '');
const sort = ref('termurah');
const page = ref(1);

const sorters: Record<string, (a: StoreProduct, b: StoreProduct) => number> = {
    termurah: (a, b) => a.price_idr - b.price_idr,
    termahal: (a, b) => b.price_idr - a.price_idr,
    nama: (a, b) => a.name.localeCompare(b.name, 'id'),
};
const found = computed(() => {
    const words = search.value.toLowerCase().trim();
    return props.products
        .filter((product) => !series.value || product.series === series.value)
        .filter((product) =>
            `${product.name} ${product.summary} ${seriesName(product.series)}`.toLowerCase().includes(words),
        )
        .toSorted(sorters[sort.value]);
});
const pages = computed(() => Math.max(1, Math.ceil(found.value.length / perPage)));
const shown = computed(() => found.value.slice((page.value - 1) * perPage, page.value * perPage));

watch([search, series, sort], () => (page.value = 1));
watch(
    () => props.initialSeries,
    (value) => (series.value = value ?? ''),
);
</script>

<template>
    <div class="flex flex-col gap-6">
        <div class="flex flex-col gap-4 sm:flex-row sm:items-center">
            <label
                class="flex min-h-[43px] flex-1 items-center gap-3 rounded-full border border-r-2 border-b-2 border-gray-400 px-6 focus-within:border-blue-600"
            >
                <AppIcon name="search" />
                <input
                    v-model="search"
                    type="search"
                    aria-label="Cari paket belajar"
                    placeholder="Cari paket belajar, misalnya “Practice” atau “Simulation”"
                    class="min-w-0 flex-1 text-base outline-none"
                />
            </label>
            <label class="flex items-center gap-3 text-base font-medium">
                Urutkan:
                <span class="w-40"><BaseSelect v-model="sort" :options="sortOptions" label="Urutkan" /></span>
            </label>
        </div>
        <PillTabs v-model="series" :options="seriesTabs" label="Seri paket" />
        <div v-if="shown.length" class="mt-4 grid gap-x-4 gap-y-12 md:grid-cols-2 xl:grid-cols-3">
            <ProductCard v-for="product in shown" :key="product.id" :product="product" />
        </div>
        <p v-else class="py-16 text-center text-base text-gray-600">{{ empty }}</p>
        <nav v-if="pages > 1" aria-label="Halaman katalog" class="flex justify-center gap-3">
            <button
                v-for="number in pages"
                :key="number"
                type="button"
                :aria-current="page === number ? 'page' : undefined"
                class="size-10 rounded-full border font-semibold"
                :class="page === number ? 'border-gray-800 bg-blue-600 text-white' : 'border-gray-100'"
                @click="page = number"
            >
                {{ number }}
            </button>
        </nav>
    </div>
</template>
