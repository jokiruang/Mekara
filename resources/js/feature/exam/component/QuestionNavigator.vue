<script setup lang="ts">
import type { AnswerDraft, ExamQuestion } from '@/repository/exam/dto';

defineProps<{ questions: ExamQuestion[]; drafts: Map<number, AnswerDraft> }>();
const index = defineModel<number>({ required: true });

function tone(draft: AnswerDraft | undefined, current: boolean) {
    const ring = current ? 'outline-2 outline-offset-2 outline-blue-600' : '';
    if (draft?.flagged) {
        return `border-gray-800 bg-yellow-200 ${ring}`;
    }
    return `${draft && draft.answer !== null ? 'border-gray-800 bg-blue-600 text-white' : 'border-gray-200 bg-white'} ${ring}`;
}
function describe(draft: AnswerDraft | undefined) {
    const answered = draft && draft.answer !== null ? 'sudah dijawab' : 'belum dijawab';
    return draft?.flagged ? `${answered}, ragu-ragu` : answered;
}
</script>

<template>
    <nav aria-label="Nomor soal" class="flex flex-col gap-4">
        <div class="grid grid-cols-[repeat(auto-fill,minmax(40px,1fr))] gap-2.5">
            <button
                v-for="(question, i) in questions"
                :key="question.id"
                type="button"
                :aria-label="`Soal ${i + 1}, ${describe(drafts.get(question.id))}`"
                :aria-current="index === i"
                class="h-10 rounded-lg border border-r-2 border-b-2 font-semibold"
                :class="tone(drafts.get(question.id), index === i)"
                @click="index = i"
            >
                {{ i + 1 }}
            </button>
        </div>
        <ul class="flex flex-wrap gap-x-4 gap-y-1 text-xs text-gray-600">
            <li class="flex items-center gap-1.5"><span class="size-3 rounded bg-blue-600" />Dijawab</li>
            <li class="flex items-center gap-1.5"><span class="size-3 rounded bg-yellow-200" />Ragu-ragu</li>
            <li class="flex items-center gap-1.5"><span class="size-3 rounded border border-gray-300" />Kosong</li>
        </ul>
    </nav>
</template>
