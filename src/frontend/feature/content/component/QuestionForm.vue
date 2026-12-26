<script setup lang="ts">
import { computed } from 'vue';
import BaseSelect from '@/components/ui/BaseSelect.vue';
import FileField from '@/components/ui/FileField.vue';
import FormField from '@/components/ui/FormField.vue';
import IconButton from '@/components/ui/IconButton.vue';
import type { Domain, Question } from '@/repository/content/dto';
import { difficultyOptions, domainOptions, kindOptions } from '../data';
import StimulusField from './StimulusField.vue';

defineProps<{ uploading: boolean; withDomain: boolean }>();
const emit = defineEmits<{ attach: [file: File] }>();
const question = defineModel<Question>({ required: true });

const domain = computed({
    get: () => question.value.domain ?? '',
    set: (value: string) => (question.value.domain = (value || null) as Domain | null),
});
const hasOptions = computed(() => question.value.kind === 'pg' || question.value.kind === 'majemuk');

function toggleKey(index: number) {
    const single = question.value.kind === 'pg';
    question.value.options.forEach((option, at) => {
        if (at === index) {
            option.is_correct = single || !option.is_correct;
        } else if (single) {
            option.is_correct = false;
        }
    });
}

function addOption() {
    const label = String.fromCharCode(65 + question.value.options.length);
    question.value.options.push({ label, body: '', is_correct: false });
}

function removeOption(index: number) {
    question.value.options.splice(index, 1);
    question.value.options.forEach((option, at) => (option.label = String.fromCharCode(65 + at)));
}
</script>

<template>
    <div class="flex flex-col gap-4 md:flex-row">
        <FormField label="Tipe Soal"><BaseSelect v-model="question.kind" :options="kindOptions" /></FormField>
        <FormField v-if="withDomain" label="Domain">
            <BaseSelect v-model="domain" :options="domainOptions" placeholder="Pilih domain" />
        </FormField>
        <FormField label="Topik">
            <input v-model="question.topic" maxlength="100" class="field" placeholder="Penalaran Logis" />
        </FormField>
        <FormField label="Kesulitan"
            ><BaseSelect v-model="question.difficulty" :options="difficultyOptions"
        /></FormField>
    </div>
    <FileField
        label="Gambar Stimulus"
        accept="image/png,image/jpeg,image/webp"
        hint="PNG, JPG, atau WebP. Maksimal 2 MB."
        :busy="uploading"
        @pick="emit('attach', $event)"
    >
        <div v-if="question.image_url" class="flex items-start gap-2">
            <img :src="question.image_url" alt="Gambar stimulus" class="max-h-52 rounded-md border border-gray-100" />
            <IconButton
                icon="close"
                label="Hapus gambar"
                tone="red"
                @click="Object.assign(question, { image_path: null, image_url: null })"
            />
        </div>
    </FileField>
    <StimulusField v-model="question.stimulus" />
    <FormField
        label="Pertanyaan"
        hint="Rumus ditulis di antara tanda $, misalnya $\frac{1}{2}$. Tabel ditulis per baris dengan tanda |, misalnya | A | B |."
    >
        <textarea
            v-model="question.body"
            rows="3"
            class="field"
            placeholder="Jika semua siswa kelas A mengikuti tryout, manakah kesimpulan yang tepat?"
        />
    </FormField>

    <fieldset v-if="hasOptions" class="flex flex-col gap-3">
        <legend class="mb-2 font-medium">
            Pilihan Jawaban
            <span class="text-xs font-normal text-gray-400">
                · {{ question.kind === 'pg' ? 'pilih satu kunci' : 'pilih semua kunci yang benar' }}
            </span>
        </legend>
        <div v-for="(option, index) in question.options" :key="index" class="flex items-center gap-2">
            <span class="w-5 font-medium">{{ option.label }}.</span>
            <input
                v-model="option.body"
                class="field"
                :aria-label="`Pilihan ${option.label}`"
                :placeholder="`Pilihan Jawaban ${option.label}`"
            />
            <button
                type="button"
                class="rounded-md border px-3 py-2 whitespace-nowrap"
                :class="
                    option.is_correct
                        ? 'border-blue-600 bg-blue-600 font-semibold text-white'
                        : 'border-gray-100 text-gray-600 hover:bg-gray-50'
                "
                :aria-pressed="option.is_correct"
                @click="toggleKey(index)"
            >
                Kunci
            </button>
            <IconButton
                icon="close"
                :label="`Hapus pilihan ${option.label}`"
                :disabled="question.options.length <= 2"
                @click="removeOption(index)"
            />
        </div>
        <button
            v-if="question.options.length < 8"
            type="button"
            class="self-start font-medium text-blue-600"
            @click="addOption"
        >
            + Tambah pilihan
        </button>
    </fieldset>

    <fieldset v-else-if="question.kind === 'benar_salah'" class="flex flex-col gap-3">
        <legend class="mb-2 font-medium">Pernyataan</legend>
        <div v-for="(statement, index) in question.statements" :key="index" class="flex items-center gap-2">
            <span class="w-5 font-medium">{{ index + 1 }}.</span>
            <input
                v-model="statement.body"
                class="field"
                :aria-label="`Pernyataan ${index + 1}`"
                placeholder="Tulis pernyataan"
            />
            <button
                v-for="choice in [true, false]"
                :key="String(choice)"
                type="button"
                class="rounded-md border px-3 py-2"
                :class="
                    statement.correct === choice
                        ? 'border-blue-600 bg-blue-600 font-semibold text-white'
                        : 'border-gray-100 text-gray-600 hover:bg-gray-50'
                "
                :aria-pressed="statement.correct === choice"
                @click="statement.correct = choice"
            >
                {{ choice ? 'Benar' : 'Salah' }}
            </button>
            <IconButton
                icon="close"
                :label="`Hapus pernyataan ${index + 1}`"
                :disabled="question.statements.length <= 1"
                @click="question.statements.splice(index, 1)"
            />
        </div>
        <button
            v-if="question.statements.length < 10"
            type="button"
            class="self-start font-medium text-blue-600"
            @click="question.statements.push({ body: '', correct: null })"
        >
            + Tambah pernyataan
        </button>
    </fieldset>

    <div v-else class="flex flex-col gap-4 md:flex-row">
        <FormField label="Kunci Jawaban" hint="Koma dan titik desimal dianggap sama.">
            <input v-model="question.numeric_answer" inputmode="decimal" class="field" placeholder="12,5" />
        </FormField>
        <FormField label="Toleransi" hint="0 berarti harus persis.">
            <input v-model="question.numeric_tolerance" inputmode="decimal" class="field" placeholder="0" />
        </FormField>
    </div>

    <FormField label="Pembahasan">
        <textarea
            v-model="question.explanation"
            rows="3"
            class="field"
            placeholder="Wajib diisi sebelum konten ditandai Siap"
        />
    </FormField>
    <FormField label="Trik Cepat">
        <textarea v-model="question.quick_trick" rows="3" class="field" placeholder="Opsional" />
    </FormField>
</template>
