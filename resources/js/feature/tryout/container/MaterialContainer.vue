<script setup lang="ts">
import NeoButton from '@/components/ui/NeoButton.vue';
import { subtestLabel } from '@/lib/subtest';
import type { ReviewSection } from '@/repository/exam/dto';
import QuestionView from '@/shared/question/QuestionView.vue';
import RichText from '@/shared/question/RichText.vue';

defineProps<{ title: string; sections: ReviewSection[]; back: string }>();
const print = () => window.print();
</script>

<template>
    <div class="page flex max-w-[860px]! flex-col gap-8 py-10">
        <div class="flex flex-wrap items-center gap-3 print:hidden">
            <p class="flex-1 text-base text-gray-600">Tekan Download, lalu pilih “Simpan sebagai PDF”.</p>
            <NeoButton :href="back" variant="white">Kembali</NeoButton>
            <NeoButton icon="download" @click="print">Download</NeoButton>
        </div>
        <h1 class="text-[32px] leading-tight font-semibold">{{ title }}</h1>
        <section v-for="section in sections" :key="section.subtest" class="flex flex-col gap-6">
            <h2 class="border-b-2 border-gray-800 pb-2 text-2xl font-semibold">{{ subtestLabel[section.subtest] }}</h2>
            <article
                v-for="(question, index) in section.questions"
                :key="question.id"
                class="flex flex-col gap-3 border-b border-gray-100 pb-6"
            >
                <h3 class="text-base font-semibold">
                    Soal {{ index + 1 }}<span v-if="question.excluded"> (dibatalkan)</span>
                </h3>
                <QuestionView
                    :question="question"
                    :solution="{
                        options: question.correct_options,
                        statements: question.correct_statements,
                        key: question.key,
                    }"
                />
                <div class="text-base">
                    <p class="font-semibold">Pembahasan</p>
                    <RichText :text="question.explanation" />
                </div>
                <div v-if="question.quick_trick" class="text-base">
                    <p class="font-semibold">Trik Cepat</p>
                    <RichText :text="question.quick_trick" />
                </div>
            </article>
        </section>
    </div>
</template>
