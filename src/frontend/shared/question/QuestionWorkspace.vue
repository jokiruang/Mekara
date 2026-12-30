<script setup lang="ts">
import { computed } from 'vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import type { Answer, AnswerDraft, ExamQuestion } from '@/repository/exam/dto';
import QuestionNavigator from './QuestionNavigator.vue';
import QuestionView from './QuestionView.vue';

const props = defineProps<{
    caption: string;
    questions: ExamQuestion[];
    drafts: Map<number, AnswerDraft>;
    locked?: boolean;
    solution?: { options: string[]; statements: (boolean | null)[]; key: string };
}>();
const emit = defineEmits<{ answer: [answer: Answer]; flag: [] }>();
const index = defineModel<number>('index', { required: true });

const question = computed(() => props.questions[index.value]);
const draft = computed(() => (question.value ? props.drafts.get(question.value.id) : undefined));
</script>

<template>
    <div v-if="question" class="page grid gap-6 py-6 lg:grid-cols-[1fr_320px] lg:py-10">
        <section class="neo-card flex min-w-0 flex-col gap-6 p-5 sm:p-6">
            <div class="flex flex-wrap items-center justify-between gap-3 border-b border-gray-100 pb-4">
                <h1 class="text-xl leading-tight font-semibold">
                    Soal {{ index + 1 }}<span class="font-normal text-gray-500">/{{ questions.length }}</span>
                </h1>
                <p class="text-gray-600">{{ caption }}</p>
            </div>
            <slot name="notice" />
            <QuestionView
                :key="question.id"
                :question="question"
                :disabled="locked"
                :solution="solution"
                :model-value="draft?.answer ?? null"
                @update:model-value="emit('answer', $event)"
            />
            <slot name="explanation" />
            <div class="mt-auto grid grid-cols-2 gap-3 border-t border-gray-100 pt-5 sm:grid-cols-3">
                <NeoButton variant="white" :disabled="index === 0" @click="index--">Sebelumnya</NeoButton>
                <NeoButton
                    :variant="draft?.flagged ? 'yellow' : 'white'"
                    :aria-pressed="Boolean(draft?.flagged)"
                    :disabled="locked"
                    class="order-last col-span-2 sm:order-none sm:col-span-1"
                    @click="emit('flag')"
                    >Ragu-ragu</NeoButton
                >
                <NeoButton :disabled="index === questions.length - 1" @click="index++">Selanjutnya</NeoButton>
            </div>
        </section>
        <aside class="neo-card self-start p-5 lg:sticky lg:top-24">
            <h2 class="mb-4 text-base font-semibold">Nomor Soal</h2>
            <QuestionNavigator v-model="index" :questions="questions" :drafts="drafts" />
        </aside>
    </div>
</template>
