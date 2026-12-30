<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import { rupiah, waktu } from '@/lib/format';
import type { StudentOrder } from '@/repository/store/dto';
import { orderStatus } from '../data';

const props = defineProps<{ order: StudentOrder }>();
const page = usePage();
const rows = computed(() => [
    ['Nomor transaksi', props.order.invoice],
    ['Pembeli', page.props.auth.user?.name],
    ['Produk', props.order.product_name],
    ['Waktu pembayaran', waktu(props.order.paid_at)],
    ['Metode', props.order.payment_url ? 'DOKU Checkout' : 'QRIS'],
    ['Status', orderStatus[props.order.status].label],
    ['Total', rupiah(props.order.amount_idr)],
    ...(props.order.refunded_idr ? [['Refund', rupiah(props.order.refunded_idr)]] : []),
]);
</script>

<template>
    <dl class="neo-card flex w-full max-w-md flex-col gap-3 p-6 text-left text-base">
        <div v-for="[label, value] in rows" :key="label" class="flex justify-between gap-4">
            <dt class="text-gray-600">{{ label }}</dt>
            <dd class="text-right font-medium">{{ value }}</dd>
        </div>
    </dl>
</template>
