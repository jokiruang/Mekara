<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue';
import { subtestLabel } from '@/lib/subtest';
import type { PreviewContent, Question } from '@/repository/content/dto';
import type { AnswerDraft } from '@/repository/exam/dto';
import CenteredMessage from '@/shared/component/CenteredMessage.vue';
import QuestionWorkspace from '@/shared/question/QuestionWorkspace.vue';
import RichText from '@/shared/question/RichText.vue';
import PreviewHeader from '../component/PreviewHeader.vue';

const props = defineProps<{ content: PreviewContent }>();
const subtest = ref(props.content.sections[0]?.subtest ?? '');
const reveal = ref(false);
const index = ref(0);
const drafts = reactive(new Map<number, AnswerDraft>());
const options = props.content.sections.map((item) => ({ value: item.subtest, label: subtestLabel[item.subtest] }));
const section = computed(() => props.content.sections.find((item) => item.subtest === subtest.value));
const question = computed(() => section.value?.questions[index.value]);
const questions = computed(() => section.value?.questions.map(asExam) ?? []);

watch(subtest, () => {
    index.value = 0;
    drafts.clear();
});

const asExam = (question: Question, id: number) => ({
    ...question,
    id,
    options: question.kind === 'pg' || question.kind === 'majemuk' ? question.options : [],
    statements: question.kind === 'benar_salah' ? question.statements.map((item) => item.body) : [],
});
function solution(question: Question) {
    const correct = question.options.filter((item) => item.is_correct).map((item) => item.label);
    const statements = question.statements.map((item) => item.correct);
    const keys = {
        pg: correct.join(', '),
        majemuk: correct.join(', '),
        benar_salah: statements.map((value) => (value ? 'B' : 'S')).join(', '),
        isian_angka: question.numeric_answer,
    };
    return { options: correct, statements, key: keys[question.kind] };
}
function change(patch: Partial<Pick<AnswerDraft, 'answer' | 'flagged'>>) {
    const current = drafts.get(index.value) ?? { question_id: index.value, answer: null, flagged: false, revision: 0 };
    drafts.set(index.value, { ...current, ...patch });
}
</script>

<template>
    <PreviewHeader
        v-model:subtest="subtest"
        v-model:reveal="reveal"
        :options="options"
        :minutes="section?.duration_minutes ?? 0"
    />
    <main>
        <QuestionWorkspace
            v-if="question"
            :key="subtest"
            v-model:index="index"
            :caption="`${content.title}, ${subtestLabel[subtest]}`"
            :questions="questions"
            :drafts="drafts"
            :solution="reveal ? solution(question) : undefined"
            @answer="change({ answer: $event })"
            @flag="change({ flagged: !drafts.get(index)?.flagged })"
        >
            <template v-if="reveal" #explanation>
                <section class="rounded-lg bg-blue-50 p-4 text-base">
                    <h2 class="mb-2 font-semibold">Pembahasan</h2>
                    <RichText :text="question.explanation" />
                </section>
                <section v-if="question.quick_trick" class="rounded-lg bg-yellow-50 p-4 text-base">
                    <h2 class="mb-2 font-semibold">Trik Cepat</h2>
                    <RichText :text="question.quick_trick" />
                </section>
            </template>
        </QuestionWorkspace>
        <CenteredMessage v-else lead="Belum ada" highlight="soal" text="Tambahkan soal di subtes ini dulu." />
    </main>
</template>
