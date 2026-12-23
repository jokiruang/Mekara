<script setup lang="ts">
import { computed, ref } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { rupiah, waktu } from '@/lib/format';
import type { StudentOrder } from '@/repository/store/dto';
import { orderStatus } from '../data';

const props = defineProps<{ orders: StudentOrder[] }>();
const search = ref('');
const shown = computed(() => {
    const words = search.value.toLowerCase().trim();
    return props.orders.filter((order) => `${order.invoice} ${order.product_name}`.toLowerCase().includes(words));
});
</script>

<template>
    <div class="page flex flex-col gap-6 py-10">
        <h1 class="page-title">Riwayat Pembelian</h1>
        <label
            class="flex h-[43px] items-center gap-3 rounded-full border border-r-2 border-b-2 border-gray-400 px-6 focus-within:border-blue-600"
        >
            <AppIcon name="search" />
            <input
                v-model="search"
                type="search"
                aria-label="Cari transaksi"
                placeholder="Cari ID transaksi atau nama paket..."
                class="min-w-0 flex-1 text-base outline-none"
            />
        </label>
        <article
            v-for="order in shown"
            :key="order.id"
            class="neo-card grid gap-5 p-6 sm:grid-cols-2 lg:grid-cols-[1.2fr_1.2fr_1fr_auto] lg:items-center"
        >
            <h2 class="text-2xl leading-tight font-semibold">{{ order.product_name }}</h2>
            <div class="flex flex-col gap-3 text-base lg:border-l lg:border-gray-100 lg:pl-6">
                <p>
                    <span class="block text-gray-600">ID Transaksi</span
                    ><span class="font-medium">{{ order.invoice }}</span>
                </p>
                <p class="flex items-center gap-2 text-gray-600">
                    <AppIcon name="calendar" />{{ waktu(order.created_at) }}
                </p>
            </div>
            <div class="text-base lg:border-l lg:border-gray-100 lg:pl-6">
                <p class="text-gray-600">Total Pembayaran</p>
                <p class="text-xl font-semibold">{{ rupiah(order.amount_idr) }}</p>
                <span
                    class="mt-1 inline-block rounded-full px-3 py-0.5 text-xs font-medium"
                    :class="orderStatus[order.status].tone"
                    >{{ orderStatus[order.status].label }}</span
                >
            </div>
            <NeoButton :href="`/orders/${order.id}`" :variant="order.status === 'pending' ? 'blue' : 'white'">{{
                order.status === 'pending' ? 'Bayar' : 'Detail'
            }}</NeoButton>
        </article>
        <div v-if="!shown.length" class="flex flex-col items-center gap-5 py-16 text-base text-gray-600">
            Belum ada transaksi yang cocok.
            <NeoButton href="/catalog" icon="shopping-bag">Jelajahi Katalog</NeoButton>
        </div>
    </div>
</template>
