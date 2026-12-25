<script setup lang="ts">
import type { ReviewQuestion } from '@/repository/exam/dto';
import { type ReviewState, stateLabel, stateOf } from '../data';

defineProps<{ questions: ReviewQuestion[] }>();
const index = defineModel<number>({ required: true });

const tones: Record<ReviewState, string> = {
    benar: 'border-gray-800 bg-green-400 text-white',
    salah: 'border-gray-800 bg-red-400 text-white',
    kosong: 'border-gray-200 bg-white',
    batal: 'border-gray-200 bg-gray-50 text-gray-400 line-through',
};
const count = (questions: ReviewQuestion[], state: ReviewState) =>
    questions.filter((question) => stateOf(question) === state).length;
</script>

<template>
    <nav aria-label="Nomor soal" class="neo-card flex flex-col gap-4 p-5">
        <div class="grid grid-cols-[repeat(auto-fill,minmax(40px,1fr))] gap-2.5">
            <button
                v-for="(question, i) in questions"
                :key="question.id"
                type="button"
                :aria-label="`Soal ${i + 1}, ${stateLabel[stateOf(question)]}`"
                :aria-current="index === i"
                class="h-10 rounded-lg border border-r-2 border-b-2 font-semibold"
                :class="[tones[stateOf(question)], { 'outline-2 outline-offset-2 outline-blue-600': index === i }]"
                @click="index = i"
            >
                {{ i + 1 }}
            </button>
        </div>
        <ul class="flex flex-wrap gap-x-4 gap-y-1 text-xs text-gray-600">
            <li class="flex items-center gap-1.5">
                <span class="size-3 rounded bg-green-400" />Benar ({{ count(questions, 'benar') }})
            </li>
            <li class="flex items-center gap-1.5">
                <span class="size-3 rounded bg-red-400" />Salah ({{ count(questions, 'salah') }})
            </li>
            <li class="flex items-center gap-1.5">
                <span class="size-3 rounded border border-gray-300" />Kosong ({{ count(questions, 'kosong') }})
            </li>
        </ul>
    </nav>
</template>
