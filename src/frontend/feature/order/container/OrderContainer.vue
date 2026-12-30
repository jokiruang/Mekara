<script setup lang="ts">
import { computed, ref } from 'vue';
import whatsapp from '@/assets/landing/whatsapp.svg';
import AppIcon from '@/components/ui/AppIcon.vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { useWhatsapp } from '@/hooks/use-whatsapp';
import { fetchOrder } from '@/repository/store/action';
import type { StudentOrder } from '@/repository/store/dto';
import CenteredMessage from '@/shared/component/CenteredMessage.vue';
import OrderReceipt from '../component/OrderReceipt.vue';
import PaymentPending from '../component/PaymentPending.vue';
import { useOrderStream } from '../util/use-order-stream';

const props = defineProps<{ order: StudentOrder }>();
const order = ref(props.order);
useOrderStream(order);
const chat = useWhatsapp(`Halo Minka, aku butuh bantuan untuk transaksi ${props.order.invoice}.`);
const paid = computed(() => !['pending', 'expired', 'failed'].includes(order.value.status));
const processing = computed(() => paid.value && order.value.access_status === 'processing');

const message = computed(() => {
    if (order.value.status === 'pending') {
        return {
            icon: 'history',
            lead: 'Menunggu Pembayaran',
            highlight: order.value.payment_url ? 'Selesaikan, yuk!' : 'Scan QRIS-nya, yuk!',
            text: 'Setelah pembayaran berhasil, paketmu langsung aktif.',
        };
    }
    if (processing.value) {
        return {
            icon: 'history',
            lead: 'Pembayaran diterima',
            highlight: 'Akses sedang diproses',
            text: 'Kamu tidak perlu membayar lagi. Akses akan aktif otomatis.',
        };
    }
    if (paid.value) {
        const revoked = order.value.access_status === 'revoked';
        return {
            icon: 'check',
            lead: revoked ? 'Pembayaran ini' : 'Pembayaran Berhasil',
            highlight: revoked ? 'sudah direfund' : 'Selamat belajar!',
            text: revoked ? 'Akses dari pembelian ini sudah dicabut.' : 'Paketmu sudah aktif dan siap dikerjakan.',
        };
    }
    return {
        icon: 'close',
        lead: 'Pembayaran',
        highlight: order.value.status === 'expired' ? 'Kedaluwarsa' : 'Gagal',
        text: 'Tidak ada saldo yang diproses untuk transaksi ini. Kamu bisa membuat pesanan baru dari halaman paket.',
    };
});

async function check() {
    order.value = (await fetchOrder(order.value.id)) ?? order.value;
}
const print = () => window.print();
</script>

<template>
    <CenteredMessage :lead="message.lead" :highlight="message.highlight" :text="message.text">
        <template #top>
            <span
                class="flex size-[100px] items-center justify-center rounded-full border-r-2 border-b-2 border-gray-800"
                :class="
                    message.icon === 'close'
                        ? 'bg-red-500 text-white'
                        : message.icon === 'check'
                          ? 'bg-green-400 text-white'
                          : 'bg-yellow-200'
                "
                ><AppIcon :name="message.icon" :size="48"
            /></span>
        </template>
        <PaymentPending v-if="order.status === 'pending'" :order="order" @check="check" />
        <OrderReceipt v-else-if="paid" :order="order" />
        <div class="flex flex-wrap justify-center gap-4 print:hidden">
            <NeoButton v-if="processing" icon="refresh" @click="check">Cek Akses</NeoButton>
            <NeoButton v-else-if="paid && order.access_status === 'granted'" href="/my-tryouts" icon="play"
                >Buka Paket Saya</NeoButton
            >
            <NeoButton v-else-if="!paid && order.status !== 'pending'" :href="`/catalog/${order.product_id}`"
                >Beli Lagi</NeoButton
            >
            <NeoButton v-if="paid" variant="white" icon="download" @click="print">Simpan Struk</NeoButton>
            <NeoButton :href="chat" external variant="white"
                ><img :src="whatsapp" alt="" width="20" height="20" />Hubungi Minka</NeoButton
            >
        </div>
        <a href="/orders" class="text-base font-medium text-blue-600 underline print:hidden">Lihat Riwayat Pembelian</a>
    </CenteredMessage>
</template>
