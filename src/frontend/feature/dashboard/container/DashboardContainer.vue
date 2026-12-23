<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import flower from '@/assets/landing/flower-dark.svg';
import mascot from '@/assets/landing/mascot-reading.svg';
import NeoButton from '@/components/ui/NeoButton.vue';
import CatalogInvite from '@/feature/tryout/component/CatalogInvite.vue';
import ContentCard from '@/feature/tryout/component/ContentCard.vue';
import EmptyTryouts from '@/feature/tryout/component/EmptyTryouts.vue';
import AnimatedMascot from '@/shared/component/AnimatedMascot.vue';
import { persen, tanggal } from '@/lib/format';
import { categoryLabel } from '@/lib/subtest';
import type { Notice, OwnedContent, TrackerPoint } from '@/repository/exam/dto';
import type { StudentClaim } from '@/repository/store/dto';
import ScoreChart from '@/feature/performance/component/ScoreChart.vue';
import { accuracyOf, average } from '@/feature/performance/data';

const props = defineProps<{
    contents: OwnedContent[];
    tracker: TrackerPoint[];
    notices: Notice[];
    claim: StudentClaim | null;
}>();
const page = usePage();
const active = computed(() => props.contents.find((content) => content.active_attempt_id));
const scores = computed(() => props.tracker.map(accuracyOf).filter((value) => value !== null));
const stats = computed(() => [
    { label: 'Tryout dimiliki', value: String(props.contents.length) },
    { label: 'Tryout selesai', value: String(props.tracker.length) },
    { label: 'Skor terbaru', value: persen(scores.value.at(-1) ?? 0) },
    { label: 'Rata-rata skor', value: persen(average(scores.value) ?? 0) },
]);
</script>

<template>
    <div v-if="notices.length || claim?.status === 'pending_review'" class="page flex flex-col gap-2 pt-6">
        <p v-if="claim?.status === 'pending_review'" class="rounded-lg bg-yellow-50 px-4 py-3 font-medium">
            Klaim {{ claim.product_name }} sedang divalidasi Admin, paling lama 24 jam.
        </p>
        <Link
            v-for="notice in notices.slice(0, 3)"
            :key="`${notice.kind}-${notice.at}`"
            :href="notice.href"
            class="flex flex-wrap justify-between gap-2 rounded-lg bg-blue-50 px-4 py-3 font-medium hover:bg-blue-100"
        >
            {{ notice.text }}<span class="text-gray-600">{{ tanggal(notice.at) }}</span>
        </Link>
    </div>
    <EmptyTryouts v-if="!contents.length" />
    <div v-else class="page flex flex-col gap-10 py-10">
        <div>
            <h1 class="text-2xl leading-tight font-semibold">
                Selamat datang di Mekara, {{ page.props.auth.user?.name }}!
            </h1>
            <p class="mt-1 text-gray-600">Lanjutkan latihanmu dan semakin dekat dengan PTN impian.</p>
        </div>
        <section
            class="relative flex flex-col gap-6 rounded-xl bg-linear-to-b from-blue-600 to-[#013098] p-6 text-white sm:min-h-[220px] sm:justify-center lg:mb-14 lg:pl-[525px]"
        >
            <span aria-hidden="true" class="absolute inset-0 overflow-hidden rounded-xl"
                ><img :src="flower" alt="" class="absolute -top-[270px] left-[calc(75%-22px)] max-w-none"
            /></span>
            <AnimatedMascot
                :src="mascot"
                :width="477"
                :height="318"
                class="absolute top-0 left-0 hidden w-[477px] lg:block"
            />
            <div class="relative flex flex-col gap-5 sm:flex-row sm:items-center sm:justify-between">
                <div>
                    <p class="w-fit rounded-full bg-blue-400 px-2 py-0.5 text-xs font-medium">
                        {{ active ? 'Lanjutkan Pengerjaan' : 'Siap latihan?' }}
                    </p>
                    <p class="mt-3 text-xl leading-tight font-semibold">
                        {{ active?.title ?? 'Pilih tryout dan mulai kerjakan' }}
                    </p>
                    <p v-if="active" class="mt-1 text-xs font-medium">{{ categoryLabel[active.category] }}</p>
                </div>
                <NeoButton
                    :href="active ? `/exam/${active.active_attempt_id}` : '/my-tryouts'"
                    variant="yellow"
                    icon="play"
                    >{{ active ? 'Lanjutkan Pengerjaan' : 'Buka Paket Saya' }}</NeoButton
                >
            </div>
        </section>
        <dl class="grid grid-cols-2 gap-4 lg:grid-cols-4">
            <div v-for="stat in stats" :key="stat.label" class="neo-card p-5">
                <dt class="text-gray-600">{{ stat.label }}</dt>
                <dd class="mt-1 text-[28px] leading-tight font-semibold">{{ stat.value }}</dd>
            </div>
        </dl>
        <section v-if="tracker.length" class="neo-card p-6">
            <div class="mb-6 flex items-center justify-between gap-3">
                <h2 class="page-title">Perkembangan Skor</h2>
                <Link href="/performance" class="font-semibold text-blue-600 underline">Lihat performa</Link>
            </div>
            <ScoreChart :points="tracker.slice(-8)" />
        </section>
        <section>
            <div class="mb-6 flex items-center justify-between">
                <h2 class="page-title">Tryout Kamu</h2>
                <Link href="/my-tryouts" class="font-semibold text-blue-600 underline">Lihat semua</Link>
            </div>
            <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
                <ContentCard
                    v-for="content in contents.slice(0, 3)"
                    :key="content.id"
                    :content="content"
                    :max-attempts="5"
                />
                <CatalogInvite />
            </div>
        </section>
    </div>
</template>
