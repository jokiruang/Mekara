<script setup lang="ts">
import { computed, ref } from 'vue';
import BaseButton from '@/components/ui/BaseButton.vue';
import BaseModal from '@/components/ui/BaseModal.vue';
import FormField from '@/components/ui/FormField.vue';
import { importFees } from '@/repository/transaction/action';
import ProblemList from '@/shared/component/ProblemList.vue';

const emit = defineEmits<{ close: []; done: [] }>();
const text = ref('');
const busy = ref(false);
const problems = ref<string[]>([]);

const lines = computed(() =>
    text.value
        .split('\n')
        .map((line) => line.trim())
        .filter(Boolean),
);
const rows = computed(() =>
    lines.value.map((line) => {
        const [invoice, fee] = line.split(/[\t;,]/).map((part) => part.trim());
        return { invoice, fee: /^\d+$/.test(fee ?? '') ? Number(fee) : -1 };
    }),
);

async function submit() {
    const broken = rows.value.findIndex((row) => row.fee < 0);
    if (broken >= 0) {
        problems.value = [`Baris ${broken + 1} salah: ${lines.value[broken]}`];
        return;
    }
    busy.value = true;
    const result = await importFees(rows.value);
    busy.value = false;
    problems.value = result.problems;
    if (result.ok) {
        emit('done');
    }
}
</script>

<template>
    <BaseModal title="Import biaya payment gateway" @close="emit('close')">
        <form class="mt-3 flex flex-col gap-5" @submit.prevent="submit">
            <p class="text-gray-600">
                Salin nomor transaksi dan biayanya dari laporan settlement Midtrans. Satu baris satu transaksi.
            </p>
            <FormField label="Nomor transaksi dan biaya" hint="Biaya dalam rupiah tanpa titik.">
                <textarea v-model="text" required rows="8" class="field" placeholder="TRX-20261223-ABC123, 49" />
            </FormField>
            <ProblemList :problems="problems" />
            <div class="flex justify-end gap-4">
                <BaseButton variant="outline" @click="emit('close')">Batal</BaseButton>
                <BaseButton type="submit" :busy="busy" :disabled="!lines.length"
                    >Import {{ lines.length }} baris</BaseButton
                >
            </div>
        </form>
    </BaseModal>
</template>
