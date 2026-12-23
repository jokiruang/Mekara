<script setup lang="ts">
import { computed, ref } from 'vue';
import BaseSelect from '@/components/ui/BaseSelect.vue';
import { angka } from '@/lib/format';
import { subtestLabel } from '@/lib/subtest';
import type { PreviewContent, Question } from '@/repository/content/dto';
import PageTitle from '@/shared/component/PageTitle.vue';
import QuestionView from '@/shared/question/QuestionView.vue';
import RichText from '@/shared/question/RichText.vue';

const props = defineProps<{ content: PreviewContent }>();
const subtest = ref(props.content.sections[0]?.subtest ?? '');
const reveal = ref(false);
const options = props.content.sections.map((item) => ({ value: item.subtest, label: subtestLabel[item.subtest] }));
const section = computed(() => props.content.sections.find((item) => item.subtest === subtest.value));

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
</script>

<template>
    <PageTitle :title="content.title" subtitle="Tampilan siswa. Preview tidak membuat percobaan atau nilai." />
    <div class="mb-6 flex flex-wrap items-center gap-4">
        <div class="w-72"><BaseSelect v-model="subtest" :options="options" label="Subtes" /></div>
        <label class="flex items-center gap-2 font-medium">
            <input v-model="reveal" type="checkbox" class="size-4 accent-blue-600" />Tampilkan kunci dan pembahasan
        </label>
        <p v-if="section" class="text-gray-600">
            {{ angka(section.questions.length) }} soal, {{ section.duration_minutes }} menit
        </p>
    </div>
    <div class="flex max-w-4xl flex-col gap-5 font-outfit">
        <article v-for="(question, index) in section?.questions" :key="`${subtest}-${index}`" class="card">
            <h2 class="card-title mb-4">Soal {{ index + 1 }}</h2>
            <QuestionView :question="asExam(question, index)" :solution="reveal ? solution(question) : undefined" />
            <div v-if="reveal" class="mt-5 flex flex-col gap-3 rounded-lg bg-blue-50 p-4">
                <p class="font-semibold">Pembahasan</p>
                <RichText :text="question.explanation" />
                <template v-if="question.quick_trick">
                    <p class="font-semibold">Trik Cepat</p>
                    <RichText :text="question.quick_trick" />
                </template>
            </div>
        </article>
    </div>
</template>
