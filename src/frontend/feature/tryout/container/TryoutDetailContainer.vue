<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { persen, waktu } from '@/lib/format';
import { categoryLabel, subtestColor, subtestLabel } from '@/lib/subtest';
import { startAttempt } from '@/repository/exam/action';
import type { AttemptRow, OwnedContent, RoomSection } from '@/repository/exam/dto';
import ProblemList from '@/shared/component/ProblemList.vue';
import { commonRules, rules } from '../data';

const props = defineProps<{
    content: OwnedContent;
    sections: Pick<RoomSection, 'subtest' | 'question_count' | 'duration_minutes'>[];
    attempts: AttemptRow[];
    downloadable: number | null;
    maxAttempts: number;
}>();
const busy = ref(false);
const agreed = ref(false);
const problems = ref<string[]>([]);
const left = computed(() => props.maxAttempts - props.content.attempts_used);

async function start() {
    busy.value = true;
    const result = await startAttempt(props.content.id);
    busy.value = false;
    problems.value = result.problems;
    if (result.ok) {
        router.visit(`/exam/${result.id}`);
    }
}
</script>

<template>
    <div class="page grid gap-6 py-10 lg:grid-cols-2">
        <div class="flex flex-col gap-6">
            <div>
                <span class="neo-badge">{{ categoryLabel[content.category] }}</span>
                <h1 class="mt-4 text-[32px] leading-tight font-semibold">{{ content.title }}</h1>
                <p class="mt-1 text-base text-gray-600">
                    {{ content.question_count }} soal, {{ content.duration_minutes }} menit
                </p>
            </div>
            <section class="flex flex-col gap-3">
                <h2 class="page-title">Komposisi Subtes</h2>
                <ul class="flex flex-col gap-2">
                    <li
                        v-for="section in sections"
                        :key="section.subtest"
                        class="flex items-center gap-3 rounded-lg border border-gray-100 px-3 py-2.5 text-base font-medium"
                    >
                        <span
                            class="size-4 shrink-0 rounded-full"
                            :style="{ background: subtestColor[section.subtest] }"
                        />
                        <span class="flex-1">{{ subtestLabel[section.subtest] }}</span>
                        <span class="text-right text-gray-600"
                            >{{ section.question_count }} Soal | {{ section.duration_minutes }} Menit</span
                        >
                    </li>
                </ul>
            </section>
        </div>
        <div class="flex flex-col gap-6">
            <section class="neo-card flex flex-col gap-5 p-6">
                <h2 class="page-title">Sebelum mulai</h2>
                <ul class="flex list-disc flex-col gap-2 pl-5 text-base text-gray-600">
                    <li v-for="rule in [...rules[content.category], ...commonRules]" :key="rule">{{ rule }}</li>
                </ul>
                <NeoButton v-if="content.active_attempt_id" :href="`/exam/${content.active_attempt_id}`" icon="play"
                    >Lanjutkan Pengerjaan</NeoButton
                >
                <template v-else-if="left > 0">
                    <label class="flex items-start gap-3 text-base">
                        <input v-model="agreed" type="checkbox" class="mt-1 size-4 accent-blue-600" />
                        Aku sudah membaca aturan dan siap mengerjakan.
                    </label>
                    <NeoButton icon="play" :disabled="!agreed" :busy="busy" @click="start"
                        >Mulai Percobaan ke-{{ content.attempts_used + 1 }}</NeoButton
                    >
                    <p class="text-center text-gray-600">Sisa {{ left }} dari {{ maxAttempts }} percobaan.</p>
                </template>
                <p v-else class="rounded-lg bg-yellow-50 p-4 font-medium">
                    Semua percobaan sudah terpakai. Kamu tetap bisa membuka hasil dan pembahasannya.
                </p>
                <ProblemList :problems="problems" />
            </section>
            <section class="flex flex-col gap-3">
                <div class="flex items-center justify-between gap-3">
                    <h2 class="page-title">Riwayat Pengerjaan</h2>
                    <NeoButton
                        v-if="downloadable"
                        :href="`/my-tryouts/${content.id}/material`"
                        external
                        variant="white"
                        icon="download"
                        >Download Materi</NeoButton
                    >
                </div>
                <p v-if="!attempts.length" class="text-base text-gray-600">Belum ada percobaan.</p>
                <article
                    v-for="attempt in attempts"
                    :key="attempt.id"
                    class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-gray-100 p-4"
                >
                    <div>
                        <p class="text-base font-semibold">Percobaan {{ attempt.attempt_no }}</p>
                        <p class="text-gray-600">{{ waktu(attempt.finished_at ?? attempt.started_at) }}</p>
                    </div>
                    <template v-if="attempt.status === 'finished'">
                        <p class="text-xl font-semibold">
                            {{
                                persen(
                                    attempt.valid_count
                                        ? ((attempt.correct_count ?? 0) / attempt.valid_count) * 100
                                        : null,
                                )
                            }}
                        </p>
                        <NeoButton :href="`/results/${attempt.id}`" variant="white">Lihat Hasil</NeoButton>
                    </template>
                    <p v-else class="font-medium text-yellow-600">Belum selesai</p>
                </article>
            </section>
        </div>
    </div>
</template>
