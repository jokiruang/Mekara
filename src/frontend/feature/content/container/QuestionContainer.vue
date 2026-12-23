<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import BaseButton from '@/components/ui/BaseButton.vue';
import type { EditorContent } from '@/repository/content/dto';
import PageTitle from '@/shared/component/PageTitle.vue';
import ProblemList from '@/shared/component/ProblemList.vue';
import ImportDialog from '../component/ImportDialog.vue';
import QuestionForm from '../component/QuestionForm.vue';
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
    openSection,
    remove,
    attach,
    publish,
} = useControllerQuestion(props.content);

const importing = ref(false);
const active = 'border-blue-600 bg-blue-50';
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
        <BaseButton variant="outline" icon="upload" @click="importing = true">Import</BaseButton>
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
        <div class="flex flex-wrap gap-2">
            <button
                v-for="(slot, index) in section.questions"
                :key="slot.id"
                type="button"
                class="relative size-11 rounded-lg border font-medium"
                :class="slot.id === questionId ? active : idle"
                :aria-label="`Soal ${index + 1}${slot.complete ? '' : ', belum lengkap'}`"
                @click="open(slot.id)"
            >
                {{ String(index + 1).padStart(2, '0') }}
                <span v-if="!slot.complete" class="absolute top-1 right-1 size-1.5 rounded-full bg-red-400" />
            </button>
            <button
                type="button"
                aria-label="Tambah soal"
                class="flex size-11 items-center justify-center rounded-lg bg-blue-600 text-white hover:bg-blue-700"
                @click="open(null)"
            >
                <AppIcon name="add" />
            </button>
        </div>
        <p class="text-xs text-gray-400">
            {{ questionId ? `Soal ${position + 1}` : 'Soal baru' }} · {{ section.questions.length }} dari target
            {{ section.question_target }} soal
        </p>
        <p v-if="loading" class="py-20 text-center text-gray-400">Memuat soal...</p>
        <form v-else class="flex flex-col gap-6" @submit.prevent="save">
            <QuestionForm v-model="question" :uploading="uploading" @attach="attach" />
            <ProblemList :problems="problems" />
            <div class="flex gap-4">
                <BaseButton variant="outline" icon="delete" @click="remove">{{
                    questionId ? 'Hapus Soal' : 'Bersihkan'
                }}</BaseButton>
                <BaseButton type="submit" icon="save" :busy="saving">Simpan</BaseButton>
            </div>
        </form>
    </section>
    <ImportDialog v-if="importing" :content-id="content.id" @close="importing = false" />
</template>
