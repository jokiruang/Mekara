<script setup lang="ts">
import { computed } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { durasi, persen } from '@/lib/format';
import { categoryLabel, domainLabel, subtestLabel } from '@/lib/subtest';
import type { ExamResult } from '@/repository/exam/dto';
import HighlightTitle from '@/shared/component/HighlightTitle.vue';

const props = defineProps<{ result: ExamResult }>();
const stats = computed(() => [
    { label: 'Benar', icon: 'check', tone: 'bg-green-50 text-green-600', value: String(props.result.correct) },
    { label: 'Salah', icon: 'close', tone: 'bg-red-50 text-red-500', value: String(props.result.wrong) },
    { label: 'Kosong', icon: 'minus', tone: 'bg-gray-50 text-gray-600', value: String(props.result.blank) },
    {
        label: 'Waktu pengerjaan',
        icon: 'history',
        tone: 'bg-blue-50 text-blue-600',
        value: durasi(props.result.seconds),
    },
]);
</script>

<template>
    <div class="page flex max-w-[960px]! flex-col gap-8 py-10">
        <div class="flex flex-col items-center gap-4 text-center">
            <p class="text-base font-medium text-gray-600">
                {{ result.title }}, {{ categoryLabel[result.mode] }}, percobaan ke-{{ result.attempt_no }}
            </p>
            <HighlightTitle lead="Akurasi kamu" :highlight="persen(result.accuracy)" size="lg" class="items-center" />
            <p class="text-gray-600">Skor merupakan indikator latihan internal, bukan skor resmi UTBK.</p>
        </div>
        <dl class="grid grid-cols-2 gap-4 lg:grid-cols-4">
            <div v-for="stat in stats" :key="stat.label" class="neo-card flex items-center gap-4 p-5">
                <span class="flex size-11 shrink-0 items-center justify-center rounded-lg" :class="stat.tone"
                    ><AppIcon :name="stat.icon" :size="24"
                /></span>
                <div>
                    <dt class="text-gray-600">{{ stat.label }}</dt>
                    <dd class="mt-1 text-2xl leading-tight font-semibold">{{ stat.value }}</dd>
                </div>
            </div>
        </dl>
        <section class="neo-card overflow-x-auto p-6">
            <h2 class="page-title mb-4">Hasil per Subtes</h2>
            <table class="w-full min-w-[560px] text-left text-base">
                <thead class="border-b border-gray-100 text-sm text-gray-600">
                    <tr>
                        <th class="py-2 font-medium">Subtes</th>
                        <th class="py-2 font-medium">Benar</th>
                        <th class="py-2 font-medium">Salah</th>
                        <th class="py-2 font-medium">Kosong</th>
                        <th class="py-2 font-medium">Akurasi</th>
                        <th class="py-2 font-medium">Waktu</th>
                    </tr>
                </thead>
                <tbody>
                    <template v-for="section in result.sections" :key="section.subtest">
                        <tr class="border-t border-gray-50 first:border-0">
                            <td class="py-3 pr-3 font-medium">{{ subtestLabel[section.subtest] }}</td>
                            <td>{{ section.correct }}</td>
                            <td>{{ section.wrong }}</td>
                            <td>{{ section.blank }}</td>
                            <td class="font-semibold">{{ persen(section.accuracy) }}</td>
                            <td class="whitespace-nowrap">{{ durasi(section.seconds) }}</td>
                        </tr>
                        <tr v-for="item in section.domains" :key="item.domain" class="text-sm text-gray-600">
                            <td class="pr-3 pb-3 pl-4">{{ domainLabel[item.domain] }}</td>
                            <td class="pb-3">{{ item.correct }}</td>
                            <td class="pb-3">{{ item.wrong }}</td>
                            <td class="pb-3">{{ item.blank }}</td>
                            <td class="pb-3">{{ persen(item.accuracy) }}</td>
                            <td />
                        </tr>
                    </template>
                </tbody>
            </table>
        </section>
        <div class="flex flex-wrap justify-center gap-4">
            <NeoButton :href="`/results/${result.id}/review`" icon="bookmark">Lihat Pembahasan</NeoButton>
            <NeoButton :href="`/my-tryouts/${result.content_id}`" variant="white">Kembali ke Tryout</NeoButton>
        </div>
    </div>
</template>
