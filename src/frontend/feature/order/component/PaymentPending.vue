<script setup lang="ts">
import { toDataURL } from 'qrcode';
import { computed, onBeforeUnmount, onMounted, ref, watchEffect } from 'vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { rupiah } from '@/lib/format';
import type { StudentOrder } from '@/repository/store/dto';

const props = defineProps<{ order: StudentOrder }>();
const emit = defineEmits<{ check: [] }>();
const now = ref(Date.now());
const left = computed(() => Math.max(0, Math.floor((Date.parse(props.order.expires_at) - now.value) / 1000)));
const clock = computed(() => `${Math.floor(left.value / 60)}:${String(left.value % 60).padStart(2, '0')}`);
const qr = ref('');
let ticker = 0;

watchEffect(async () => {
    if (props.order.qr_content) {
        qr.value = await toDataURL(props.order.qr_content, { width: 560, margin: 4 });
    }
});
onMounted(() => {
    ticker = window.setInterval(() => (now.value = Date.now()), 1000);
});
onBeforeUnmount(() => {
    window.clearInterval(ticker);
});
</script>

<template>
    <div class="neo-card flex w-full max-w-md flex-col items-center gap-4 p-6">
        <p class="text-base font-medium">{{ order.product_name }}</p>
        <p class="text-[32px] leading-tight font-semibold">{{ rupiah(order.amount_idr) }}</p>
        <template v-if="qr && left > 0">
            <img :src="qr" alt="Kode QRIS untuk membayar" class="w-full max-w-[280px]" />
            <p class="text-gray-600">Scan dengan aplikasi bank atau dompet digital mana pun.</p>
            <p role="timer" class="font-medium">
                Berlaku <span class="font-semibold text-red-500 tabular-nums">{{ clock }}</span> lagi
            </p>
        </template>
        <template v-else-if="order.payment_url && left > 0">
            <p class="text-gray-600">Pilih metode dan selesaikan pembayaran di halaman DOKU.</p>
            <NeoButton :href="order.payment_url" external class="w-full">Bayar Sekarang</NeoButton>
            <p role="timer" class="font-medium">
                Berlaku <span class="font-semibold text-red-500 tabular-nums">{{ clock }}</span> lagi
            </p>
        </template>
        <p v-else class="py-6 text-gray-600">
            {{
                left
                    ? 'Pembayaran sedang disiapkan. Tunggu sebentar.'
                    : 'Waktu bayar habis. Kami sedang memeriksa status terakhirnya.'
            }}
        </p>
        <NeoButton variant="white" icon="refresh" class="w-full" @click="emit('check')">Cek Status</NeoButton>
    </div>
</template>
