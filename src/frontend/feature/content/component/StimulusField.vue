<script setup lang="ts">
import { ref } from 'vue';
import FormField from '@/components/ui/FormField.vue';
import { parseCsv, toTable } from '@/lib/csv';
import RichText from '@/shared/question/RichText.vue';

const MAX_ROWS = 50;
const MAX_COLUMNS = 12;

const stimulus = defineModel<string>({ required: true });
const problem = ref('');

async function addTable(event: Event) {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) {
        return;
    }
    const text = await file.text();
    input.value = '';
    const rows = parseCsv(text);
    // File Excel yang diganti namanya jadi .csv terbaca sebagai karakter rusak.
    if (!rows.length || /[\0\uFFFD]/.test(text)) {
        problem.value = 'File tidak bisa dibaca. Simpan dari Excel sebagai "CSV UTF-8".';
    } else if (rows.length > MAX_ROWS || rows.some((row) => row.length > MAX_COLUMNS)) {
        problem.value = `Tabel maksimal ${MAX_ROWS} baris dan ${MAX_COLUMNS} kolom.`;
    } else {
        problem.value = '';
        stimulus.value = [stimulus.value.trimEnd(), toTable(rows)].filter(Boolean).join('\n\n');
    }
}
</script>

<template>
    <div class="flex flex-col gap-2">
        <FormField label="Stimulus">
            <textarea
                v-model="stimulus"
                rows="4"
                class="field"
                placeholder="Teks bacaan, tabel, atau konteks soal (opsional)"
            />
        </FormField>
        <label class="cursor-pointer self-start font-medium text-blue-600 focus-within:underline">
            + Tambah tabel dari CSV
            <input type="file" accept=".csv,text/csv" class="sr-only" @change="addTable" />
        </label>
        <p v-if="problem" role="alert" class="text-red-600">{{ problem }}</p>
        <div v-if="stimulus.includes('|')" class="rounded-lg bg-gray-50/50 p-4">
            <p class="mb-2 text-xs text-gray-400">Tampilan di siswa</p>
            <RichText :text="stimulus" />
        </div>
    </div>
</template>
