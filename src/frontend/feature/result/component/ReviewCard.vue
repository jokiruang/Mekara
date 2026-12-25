<script setup lang="ts">
import { computed, ref } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { toggleFavorite } from '@/repository/exam/action';
import type { ReviewQuestion } from '@/repository/exam/dto';
import QuestionView from '@/shared/question/QuestionView.vue';
import RichText from '@/shared/question/RichText.vue';
import ReportDialog from './ReportDialog.vue';

const props = defineProps<{ question: ReviewQuestion; heading: string; hideStatus?: boolean }>();
const favorite = ref(props.question.favorite);
const reporting = ref(false);
const reported = ref(false);
const trick = ref(false);

const status = computed(() => {
    if (props.question.excluded) {
        return { text: 'Soal dibatalkan, tidak dihitung', tone: 'bg-gray-50 text-gray-600' };
    }
    if (props.question.answer === null) {
        return { text: 'Kosong', tone: 'bg-yellow-50 text-yellow-600' };
    }
    return props.question.is_correct
        ? { text: 'Benar', tone: 'bg-green-50 text-green-600' }
        : { text: 'Salah', tone: 'bg-red-50 text-red-500' };
});

async function mark() {
    favorite.value = !favorite.value;
    if (!(await toggleFavorite(props.question.id)).ok) {
        favorite.value = !favorite.value;
    }
}
</script>

<template>
    <article class="neo-card flex flex-col gap-5 p-5 sm:p-6">
        <div class="flex flex-wrap items-center gap-3 border-b border-gray-100 pb-4">
            <h2 class="flex-1 text-xl leading-tight font-semibold">{{ heading }}</h2>
            <span v-if="!hideStatus" class="rounded-full px-3 py-1 text-xs font-semibold" :class="status.tone">{{
                status.text
            }}</span>
            <button
                type="button"
                :aria-pressed="favorite"
                aria-label="Simpan soal ke favorit"
                class="flex size-10 shrink-0 items-center justify-center rounded-lg border border-r-2 border-b-2 border-gray-800 hover:bg-gray-50"
                @click="mark"
            >
                <AppIcon :name="favorite ? 'star' : 'star-outline'" :class="{ 'text-yellow-200': favorite }" />
            </button>
        </div>
        <QuestionView
            :question="question"
            :model-value="question.answer"
            :solution="{
                options: question.correct_options,
                statements: question.correct_statements,
                key: question.key,
            }"
        />
        <section class="rounded-lg bg-blue-50 p-4 text-base">
            <h3 class="mb-2 font-semibold">Pembahasan</h3>
            <RichText :text="question.explanation" />
        </section>
        <section v-if="question.quick_trick && trick" class="rounded-lg bg-yellow-50 p-4 text-base">
            <h3 class="mb-2 font-semibold">Trik Cepat</h3>
            <RichText :text="question.quick_trick" />
        </section>
        <div class="flex flex-wrap items-center gap-3">
            <NeoButton v-if="question.quick_trick" variant="yellow" :aria-expanded="trick" @click="trick = !trick">{{
                trick ? 'Sembunyikan Trik Cepat' : 'Show Trik Cepat'
            }}</NeoButton>
            <p v-if="reported" role="status" class="font-medium text-green-600">Laporan terkirim. Terima kasih!</p>
            <NeoButton v-else variant="white" icon="flag" @click="reporting = true">Laporkan Soal</NeoButton>
        </div>
        <ReportDialog
            v-if="reporting"
            :question-id="question.id"
            @close="reporting = false"
            @done="((reporting = false), (reported = true))"
        />
    </article>
</template>
