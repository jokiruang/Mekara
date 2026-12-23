<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { rupiah } from '@/lib/format';
import type { StudentOrder } from '@/repository/store/dto';

const props = defineProps<{ order: StudentOrder }>();
const emit = defineEmits<{ check: [] }>();
const now = ref(Date.now());
const left = computed(() => Math.max(0, Math.floor((Date.parse(props.order.expires_at) - now.value) / 1000)));
const clock = computed(() => `${Math.floor(left.value / 60)}:${String(left.value % 60).padStart(2, '0')}`);
let ticker = 0;
let poller = 0;

onMounted(() => {
    ticker = window.setInterval(() => (now.value = Date.now()), 1000);
    poller = window.setInterval(() => document.visibilityState === 'visible' && emit('check'), 4000);
});
onBeforeUnmount(() => {
    window.clearInterval(ticker);
    window.clearInterval(poller);
});
</script>

<template>
    <div class="neo-card flex w-full max-w-md flex-col items-center gap-4 p-6">
        <p class="text-base font-medium">{{ order.product_name }}</p>
        <p class="text-[32px] leading-tight font-semibold">{{ rupiah(order.amount_idr) }}</p>
        <template v-if="order.qr_url && left > 0">
            <img :src="order.qr_url" alt="Kode QRIS untuk membayar" width="260" height="260" class="size-[260px]" />
            <p class="text-gray-600">Scan dengan aplikasi bank atau dompet digital mana pun.</p>
            <p role="timer" class="font-medium">
                Berlaku <span class="font-semibold text-red-500 tabular-nums">{{ clock }}</span> lagi
            </p>
        </template>
        <p v-else class="py-6 text-gray-600">
            {{
                left
                    ? 'QR sedang disiapkan. Tunggu sebentar.'
                    : 'Waktu bayar habis. Kami sedang memeriksa status terakhirnya.'
            }}
        </p>
        <NeoButton variant="white" icon="refresh" class="w-full" @click="emit('check')">Cek Status</NeoButton>
    </div>
</template>
