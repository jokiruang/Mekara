<script setup lang="ts">
import { computed, nextTick, ref, useTemplateRef, watch } from 'vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { subtestLabel } from '@/lib/subtest';
import type { ReviewSection } from '@/repository/exam/dto';
import PillTabs from '@/shared/component/PillTabs.vue';
import ReviewCard from '../component/ReviewCard.vue';
import ReviewNavigator from '../component/ReviewNavigator.vue';

const props = defineProps<{
    attempt: { id: number; content_id: number; title: string; attempt_no: number };
    sections: ReviewSection[];
}>();
const subtest = ref(props.sections[0]?.subtest ?? '');
const index = ref(0);
const top = useTemplateRef<HTMLDivElement>('top');
const tabs = props.sections.map((section) => ({ value: section.subtest, label: subtestLabel[section.subtest] }));
const questions = computed(() => props.sections.find((section) => section.subtest === subtest.value)?.questions ?? []);
const question = computed(() => questions.value[index.value]);

watch(subtest, () => (index.value = 0));
watch(index, async () => {
    await nextTick();
    if (top.value && top.value.getBoundingClientRect().top < 0) {
        top.value.scrollIntoView({ behavior: 'smooth' });
    }
});
</script>

<template>
    <div class="page flex max-w-[1200px]! flex-col gap-6 py-10">
        <div class="flex flex-wrap items-center justify-between gap-4">
            <div>
                <h1 class="text-2xl leading-tight font-semibold">Pembahasan {{ attempt.title }}</h1>
                <p class="mt-1 text-gray-600">Percobaan ke-{{ attempt.attempt_no }}</p>
            </div>
            <NeoButton :href="`/results/${attempt.id}`" variant="white">Kembali ke Hasil</NeoButton>
        </div>
        <PillTabs v-if="tabs.length > 1" v-model="subtest" :options="tabs" label="Subtes" />
        <div ref="top" class="grid scroll-mt-4 items-start gap-6 lg:grid-cols-[1fr_320px]">
            <ReviewNavigator v-model="index" :questions="questions" class="lg:sticky lg:top-4 lg:order-last" />
            <div v-if="question" class="flex min-w-0 flex-col gap-4">
                <ReviewCard :key="question.id" :question="question" :heading="`Soal ${index + 1}`" />
                <div class="flex items-center justify-between gap-3">
                    <NeoButton variant="white" :disabled="index === 0" @click="index--">Sebelumnya</NeoButton>
                    <span class="text-gray-600">{{ index + 1 }} dari {{ questions.length }}</span>
                    <NeoButton :disabled="index === questions.length - 1" @click="index++">Berikutnya</NeoButton>
                </div>
            </div>
            <p v-else class="py-12 text-center text-base text-gray-600">Belum ada soal di subtes ini.</p>
        </div>
    </div>
</template>
