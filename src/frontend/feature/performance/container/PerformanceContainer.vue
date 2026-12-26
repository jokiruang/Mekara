<script setup lang="ts">
import { computed, ref } from 'vue';
import BaseSelect from '@/components/ui/BaseSelect.vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { persen } from '@/lib/format';
import { activeSubtestLabel, categoryLabel, subtestColor, subtestLabel } from '@/lib/subtest';
import type { TrackerPoint } from '@/repository/exam/dto';
import PillTabs from '@/shared/component/PillTabs.vue';
import ScoreChart from '../component/ScoreChart.vue';
import { accuracyOf, average, bySubtest, periodOptions } from '../data';

const props = defineProps<{ points: TrackerPoint[] }>();
const category = ref(props.points.at(-1)?.category ?? 'latihan');
const period = ref('');
const subtest = ref('');
const tabs = Object.entries(categoryLabel).map(([value, label]) => ({ value, label }));
/** Subtes lama hanya muncul untuk siswa yang pernah mengerjakannya. */
const taken = new Set(props.points.flatMap((point) => point.sections ?? []).map((section) => section.subtest));
const subtestOptions = Object.entries(subtestLabel)
    .filter(([value]) => value in activeSubtestLabel || taken.has(value))
    .map(([value, label]) => ({ value, label }));

/** Dengan filter subtes, nilai tiap titik adalah nilai subtes itu saja. */
const shown = computed(() => {
    const since = period.value ? Date.now() - Number(period.value) * 86_400_000 : 0;
    return props.points
        .filter((point) => point.category === category.value && Date.parse(point.finished_at) >= since)
        .flatMap((point) => {
            if (!subtest.value) {
                return [point];
            }
            const section = point.sections?.find((item) => item.subtest === subtest.value);
            return section ? [{ ...point, ...section, sections: [section] }] : [];
        });
});
const scores = computed(() => shown.value.map(accuracyOf).filter((value) => value !== null));
const stats = computed(() => [
    { label: 'Skor terbaru', value: persen(scores.value.at(-1) ?? 0) },
    { label: 'Skor tertinggi', value: persen(scores.value.length ? Math.max(...scores.value) : 0) },
    { label: 'Rata-rata', value: persen(average(scores.value) ?? 0) },
    { label: 'Tryout dikerjakan', value: String(shown.value.length) },
]);
const subtests = computed(() => bySubtest(shown.value));
</script>

<template>
    <div class="page flex flex-col gap-6 py-10">
        <div>
            <h1 class="page-title">Performance Tracker</h1>
            <p class="mt-1 text-gray-600">
                Dihitung dari percobaan pertama tiap tryout. Skor adalah indikator latihan internal, bukan skor resmi
                UTBK.
            </p>
        </div>
        <PillTabs v-model="category" :options="tabs" label="Jenis tryout" />
        <div class="grid gap-3 sm:max-w-xl sm:grid-cols-2">
            <BaseSelect v-model="period" :options="periodOptions" label="Periode" />
            <BaseSelect v-model="subtest" :options="subtestOptions" placeholder="Semua subtes" label="Subtes" />
        </div>
        <div v-if="!shown.length" class="flex flex-col items-center gap-5 py-16 text-center text-base text-gray-600">
            Belum ada hasil untuk filter ini.
            <NeoButton href="/my-tryouts" icon="play">Kerjakan Tryout</NeoButton>
        </div>
        <template v-else>
            <dl class="grid grid-cols-2 gap-4 lg:grid-cols-4">
                <div v-for="stat in stats" :key="stat.label" class="neo-card p-5">
                    <dt class="text-gray-600">{{ stat.label }}</dt>
                    <dd class="mt-1 text-[28px] leading-tight font-semibold">{{ stat.value }}</dd>
                </div>
            </dl>
            <section class="neo-card p-6">
                <h2 class="page-title mb-6">Perkembangan Skor</h2>
                <ScoreChart :key="`${category}-${period}-${subtest}`" :points="shown" />
            </section>
            <section class="neo-card p-6">
                <h2 class="page-title">Kekuatan per Subtes</h2>
                <p v-if="subtests.length > 1" class="mt-1 mb-5 text-gray-600">
                    Terkuat: {{ subtestLabel[subtests[0].subtest] }}. Perlu dilatih:
                    {{ subtestLabel[subtests[subtests.length - 1].subtest] }}.
                </p>
                <ul class="mt-4 flex flex-col gap-4">
                    <li v-for="item in subtests" :key="item.subtest">
                        <p class="flex justify-between gap-3 text-base font-medium">
                            {{ subtestLabel[item.subtest] }}<span>{{ persen(item.accuracy) }}</span>
                        </p>
                        <div class="mt-1 h-3 rounded-full bg-gray-50">
                            <div
                                class="h-full rounded-full"
                                :style="{ width: `${item.accuracy}%`, background: subtestColor[item.subtest] }"
                            />
                        </div>
                    </li>
                </ul>
            </section>
        </template>
    </div>
</template>
