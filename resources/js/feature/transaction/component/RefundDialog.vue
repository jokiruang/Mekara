<script setup lang="ts">
import { ref } from 'vue';
import FormField from '@/components/ui/FormField.vue';
import { rupiah } from '@/lib/format';
import { refundPayment } from '@/repository/transaction/action';
import type { TransactionRow } from '@/repository/transaction/dto';
import ConfirmDialog from '@/shared/reusable-confirm/ConfirmDialog.vue';
import type { ApiResult } from '@/types';

const props = defineProps<{ transaction: TransactionRow }>();
const emit = defineEmits<{ close: []; done: [result: ApiResult] }>();

const remaining = props.transaction.amount_idr - props.transaction.refunded_idr;
const amount = ref(remaining);
const reference = ref('');
// Satu kunci untuk satu dialog, jadi klik ganda atau kirim ulang tidak membuat refund kedua.
const key = crypto.randomUUID();
const run = (reason: string) => refundPayment(props.transaction.id, amount.value, reason, reference.value, key);
</script>

<template>
    <ConfirmDialog
        title="Refund transaksi"
        :message="`Sisa yang bisa direfund ${rupiah(remaining)}. Refund penuh mencabut akses dari pembelian ini.`"
        confirm-label="Refund"
        with-reason
        danger
        :run="run"
        @close="emit('close')"
        @done="emit('done', $event)"
    >
        <FormField label="Nominal (Rp)"
            ><input v-model.number="amount" type="number" min="1" :max="remaining" required class="field"
        /></FormField>
        <FormField
            label="Bukti transfer manual"
            hint="Kosongkan kalau refund lewat Midtrans. Isi nomor referensi kalau uang dikembalikan manual."
        >
            <input v-model="reference" maxlength="100" class="field" />
        </FormField>
    </ConfirmDialog>
</template>
