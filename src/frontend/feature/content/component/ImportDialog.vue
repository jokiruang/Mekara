<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import BaseButton from '@/components/ui/BaseButton.vue';
import BaseModal from '@/components/ui/BaseModal.vue';
import FileField from '@/components/ui/FileField.vue';
import { confirmImport, previewImport } from '@/repository/content/action';
import type { ImportPreview } from '@/repository/content/dto';
import ProblemList from '@/shared/component/ProblemList.vue';

const props = defineProps<{ contentId: number }>();
const emit = defineEmits<{ close: [] }>();

const preview = ref<ImportPreview | null>(null);
const problems = ref<string[]>([]);
const busy = ref(false);
const failed = computed(() => preview.value?.rows.filter((row) => row.problems.length) ?? []);

async function pick(file: File) {
    busy.value = true;
    const result = await previewImport(props.contentId, file);
    busy.value = false;
    problems.value = result.problems;
    preview.value = result.data ?? null;
}

async function confirm() {
    if (!preview.value) {
        return;
    }
    busy.value = true;
    const result = await confirmImport(preview.value.batch_id);
    busy.value = false;
    problems.value = result.problems;
    if (result.ok) {
        router.visit(`/admin/contents/${props.contentId}/questions`);
    }
}
</script>

<template>
    <BaseModal title="Import soal" @close="emit('close')">
        <div class="mt-3 flex flex-col gap-5">
            <p class="text-gray-600">
                Satu baris berisi satu soal, dan soal baru masuk setelah soal yang sudah ada. Untuk soal bergambar,
                unggah ZIP berisi satu file CSV atau Excel beserta gambarnya, lalu tulis nama file gambar di kolom
                <strong>gambar</strong>. Soal LIP wajib mengisi kolom <strong>domain</strong> dengan saintek atau
                soshum.
            </p>
            <p class="flex flex-wrap gap-x-4 gap-y-1 font-medium">
                Unduh template:
                <a href="/admin/api/imports/template-zip" class="text-blue-600 underline">ZIP + gambar</a>
                <a href="/admin/api/imports/template" class="text-blue-600 underline">Excel</a>
                <a href="/admin/api/imports/template-csv" class="text-blue-600 underline">CSV</a>
            </p>
            <FileField
                label="File ZIP, Excel, atau CSV"
                accept=".zip,.xlsx,.csv,text/csv,application/zip"
                hint="Maksimal 500 soal. ZIP maksimal 50 MB, tiap gambar 2 MB. Excel dan CSV maksimal 5 MB."
                :busy="busy"
                @pick="pick"
            />
            <div v-if="preview" class="rounded-lg border border-gray-100 p-4">
                <p class="font-medium">
                    {{ preview.valid }} soal siap disimpan, {{ preview.invalid }} baris bermasalah.
                    <template v-if="preview.images">{{ preview.images }} gambar ikut terpasang.</template>
                </p>
                <p v-if="preview.unused_images.length" class="mt-2 text-yellow-600">
                    Gambar yang tidak dipakai soal mana pun: {{ preview.unused_images.join(', ') }}
                </p>
                <ul v-if="failed.length" class="mt-3 max-h-52 space-y-2 overflow-y-auto text-red-600">
                    <li v-for="row in failed" :key="row.row">Baris {{ row.row }}: {{ row.problems.join('; ') }}</li>
                </ul>
                <p v-if="preview.invalid" class="mt-3 text-gray-600">
                    Perbaiki file lalu unggah ulang. Belum ada data yang disimpan.
                </p>
            </div>
            <ProblemList :problems="problems" />
            <div class="flex justify-end gap-4">
                <BaseButton variant="outline" @click="emit('close')">Batal</BaseButton>
                <BaseButton
                    :disabled="!preview || preview.invalid > 0 || preview.valid === 0"
                    :busy="busy"
                    @click="confirm"
                >
                    Simpan {{ preview?.valid ?? 0 }} soal
                </BaseButton>
            </div>
        </div>
    </BaseModal>
</template>
