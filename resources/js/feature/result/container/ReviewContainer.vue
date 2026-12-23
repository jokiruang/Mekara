<script setup lang="ts">
import { computed, ref } from 'vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { subtestLabel } from '@/lib/subtest';
import type { ReviewSection } from '@/repository/exam/dto';
import PillTabs from '@/shared/component/PillTabs.vue';
import ReviewCard from '../component/ReviewCard.vue';
import { filters } from '../data';

const props = defineProps<{
    attempt: { id: number; content_id: number; title: string; attempt_no: number };
    sections: ReviewSection[];
}>();
const subtest = ref(props.sections[0]?.subtest ?? '');
const filter = ref('');
const tabs = props.sections.map((section) => ({ value: section.subtest, label: subtestLabel[section.subtest] }));

const questions = computed(() =>
    (props.sections.find((section) => section.subtest === subtest.value)?.questions ?? [])
        .map((question, index) => ({ question, number: index + 1 }))
        .filter(({ question }) => {
            if (!filter.value) {
                return true;
            }
            if (question.excluded) {
                return false;
            }
            const state = question.answer === null ? 'kosong' : question.is_correct ? 'benar' : 'salah';
            return state === filter.value;
        }),
);
</script>

<template>
    <div class="page flex max-w-[960px]! flex-col gap-6 py-10">
        <div class="flex flex-wrap items-center justify-between gap-4">
            <div>
                <h1 class="text-2xl leading-tight font-semibold">Pembahasan {{ attempt.title }}</h1>
                <p class="mt-1 text-gray-600">Percobaan ke-{{ attempt.attempt_no }}</p>
            </div>
            <NeoButton :href="`/results/${attempt.id}`" variant="white">Kembali ke Hasil</NeoButton>
        </div>
        <PillTabs v-if="tabs.length > 1" v-model="subtest" :options="tabs" label="Subtes" />
        <PillTabs v-model="filter" :options="filters" label="Status jawaban" />
        <ReviewCard
            v-for="{ question, number } in questions"
            :key="question.id"
            :question="question"
            :heading="`Soal ${number}`"
        />
        <p v-if="!questions.length" class="py-12 text-center text-base text-gray-600">Tidak ada soal di filter ini.</p>
    </div>
</template>
