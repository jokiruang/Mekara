<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import BaseButton from '@/components/ui/BaseButton.vue';
import type { EditorContent } from '@/repository/content/dto';
import PageTitle from '@/shared/component/PageTitle.vue';
import ProblemList from '@/shared/component/ProblemList.vue';
import ImportDialog from '../component/ImportDialog.vue';
import QuestionForm from '../component/QuestionForm.vue';
import { domainOptions } from '../data';
import { useControllerQuestion } from '../util/use-controller-question';

const props = defineProps<{ content: EditorContent }>();
const {
    sections,
    section,
    sectionIndex,
    question,
    questionId,
    position,
    problems,
    saving,
    uploading,
    loading,
    dirty,
    save,
    open,
    next,
    openSection,
    withDomain,
    remove,
    attach,
    publish,
} = useControllerQuestion(props.content);

const importing = ref(false);
const domain = ref('');
const domainFilters = [{ value: '', label: 'Semua' }, ...domainOptions, { value: 'none', label: 'Belum dipilih' }];
/** Nomor soal tetap nomor aslinya walau daftarnya disaring. */
const slots = computed(() =>
    section.value.questions
        .map((slot, index) => ({ ...slot, index }))
        .filter((slot) => !withDomain.value || !domain.value || (slot.domain ?? 'none') === domain.value),
);
const countOf = (value: string) =>
    section.value.questions.filter((slot) => !value || (slot.domain ?? 'none') === value).length;
// Konten subtes hanya punya satu subtes, jadi nomor berikutnya selalu tampil dan tombol tambah tidak perlu.
const single = props.content.category === 'subtes';
const active = 'border-blue-600 bg-blue-50';
const number = (index: number) => String(index + 1).padStart(2, '0');
const idle = 'border-gray-100 hover:bg-gray-50';
</script>

<template>
    <PageTitle
        :title="content.title"
        :subtitle="`${content.code} · ${content.revising ? 'Revisi. Siswa tetap memakai versi lama sampai revisi ini ditandai Siap.' : 'Lengkapi soal setiap subtes lalu tandai Siap.'}`"
    >
        <BaseButton variant="outline" icon="settings" @click="router.visit(`/admin/contents/${content.id}/edit`)"
            >Atur Subtes</BaseButton
        >
        <BaseButton variant="outline" icon="eye" @click="router.visit(`/admin/contents/${content.id}/preview`)"
            >Preview</BaseButton
        >
        <BaseButton variant="outline" icon="download" @click="importing = true">Import</BaseButton>
        <BaseButton icon="check" @click="publish">Tandai Siap</BaseButton>
    </PageTitle>
    <section class="card flex flex-col gap-6">
        <div class="flex items-center justify-between">
            <h2 class="card-title">Kelola Soal</h2>
            <p role="status" class="text-xs text-gray-400">
                {{ saving ? 'Menyimpan...' : dirty ? 'Belum tersimpan' : questionId ? 'Tersimpan' : '' }}
            </p>
        </div>
        <div class="flex flex-wrap gap-4">
            <button
                v-for="(item, index) in sections"
                :key="item.id"
                type="button"
                class="min-w-20 rounded-full border px-4 py-2 font-medium"
                :class="index === sectionIndex ? active : idle"
                :aria-pressed="index === sectionIndex"
                @click="openSection(index)"
            >
                {{ item.subtest.toUpperCase() }}
            </button>
        </div>
        <div v-if="withDomain" role="group" aria-label="Saring domain" class="flex flex-wrap gap-2">
            <button
                v-for="item in domainFilters"
                :key="item.value"
                type="button"
                class="rounded-md border px-3 py-1.5"
                :class="domain === item.value ? active : idle"
                :aria-pressed="domain === item.value"
                @click="domain = item.value"
            >
                {{ item.label }} ({{ countOf(item.value) }})
            </button>
        </div>
        <div class="flex flex-wrap gap-2">
            <button
                v-for="slot in slots"
                :key="slot.id"
                type="button"
                class="relative size-11 rounded-lg border font-medium"
                :class="slot.id === questionId ? active : idle"
                :aria-current="slot.id === questionId"
                :aria-label="`Soal ${slot.index + 1}${slot.complete ? '' : ', belum lengkap'}`"
                @click="open(slot.id)"
            >
                {{ number(slot.index) }}
                <span v-if="!slot.complete" class="absolute top-1 right-1 size-1.5 rounded-full bg-red-400" />
            </button>
            <button
                v-if="questionId === null || single"
                type="button"
                class="size-11 rounded-lg border border-dashed font-medium"
                :class="questionId === null ? active : 'border-gray-200 text-gray-400 hover:bg-gray-50'"
                :aria-current="questionId === null"
                :aria-label="`Soal ${section.questions.length + 1}, baru`"
                @click="questionId !== null && open(null)"
            >
                {{ number(section.questions.length) }}
            </button>
            <button
                v-if="!single"
                type="button"
                aria-label="Tambah soal"
                title="Tambah soal"
                class="flex size-11 items-center justify-center rounded-lg bg-blue-600 text-white hover:bg-blue-700"
                @click="open(null)"
            >
                <AppIcon name="add" />
            </button>
        </div>
        <p class="text-xs text-gray-400">
            Soal {{ questionId ? position + 1 : `${section.questions.length + 1} (baru)` }} ·
            {{ section.questions.length }} dari target {{ section.question_target }} soal
            <template v-if="withDomain && section.saintek_target !== null">
                · {{ section.saintek_target }} Saintek, {{ section.question_target - section.saintek_target }} Soshum
            </template>
        </p>
        <p v-if="loading" class="py-20 text-center text-gray-400">Memuat soal...</p>
        <form v-else class="flex flex-col gap-6" @submit.prevent="save">
            <QuestionForm v-model="question" :uploading="uploading" :with-domain="withDomain" @attach="attach" />
            <ProblemList :problems="problems" />
            <div class="flex flex-wrap gap-4">
                <BaseButton variant="outline" icon="delete" @click="remove">{{
                    questionId ? 'Hapus Soal' : 'Bersihkan'
                }}</BaseButton>
                <BaseButton type="submit" variant="outline" icon="save" :busy="saving">Simpan</BaseButton>
                <BaseButton icon="chevron-right" :disabled="saving || (questionId === null && !dirty)" @click="next"
                    >Simpan &amp; Lanjut</BaseButton
                >
            </div>
        </form>
    </section>
    <ImportDialog v-if="importing" :content-id="content.id" @close="importing = false" />
</template>
