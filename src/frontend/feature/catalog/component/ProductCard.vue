<script setup lang="ts">
import NeoButton from '@/components/ui/NeoButton.vue';
import { seriesName } from '@/layout/studentData';
import { rupiah } from '@/lib/format';
import type { StoreProduct } from '@/repository/store/dto';
import CheckItem from '@/shared/component/CheckItem.vue';
import { benefits } from '../data';
import FavoriteButton from './FavoriteButton.vue';

defineProps<{ product: StoreProduct }>();
</script>

<template>
    <article class="flex flex-col items-center gap-6">
        <div class="neo-card flex w-full flex-1 flex-col gap-6 p-6">
            <span class="neo-badge self-start">{{ seriesName(product.series) }}</span>
            <div>
                <h3 class="text-2xl leading-tight font-semibold">{{ product.name }}</h3>
                <p class="mt-1 text-base text-gray-600">{{ product.summary }}</p>
            </div>
            <ul class="flex flex-1 flex-col gap-3 border-y border-gray-100 py-6">
                <CheckItem v-for="benefit in benefits(product)" :key="benefit">{{ benefit }}</CheckItem>
            </ul>
            <div class="flex gap-3">
                <NeoButton :href="`/catalog/${product.id}`" icon="sell" class="flex-1">Lihat Detail Produk</NeoButton>
                <FavoriteButton :product="product" />
            </div>
        </div>
        <p class="neo-card px-12 py-3 text-2xl leading-tight font-semibold">
            {{ product.owned ? 'Dimiliki' : product.price_idr ? rupiah(product.price_idr) : 'Gratis' }}
        </p>
    </article>
</template>
