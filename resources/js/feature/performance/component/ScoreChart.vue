<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import { persen, waktu } from '@/lib/format';
import type { TrackerPoint } from '@/repository/exam/dto';
import { accuracyOf } from '../data';

const props = defineProps<{ points: TrackerPoint[] }>();
const active = ref<number | null>(null);
const dots = computed(() =>
    props.points.map((point, index) => ({
        point,
        score: accuracyOf(point),
        x: props.points.length > 1 ? (index / (props.points.length - 1)) * 100 : 50,
        y: 100 - (accuracyOf(point) ?? 0),
    })),
);
const scored = computed(() => dots.value.filter((dot) => dot.score !== null));
const line = computed(() => scored.value.map((dot, i) => `${i ? 'L' : 'M'}${dot.x},${dot.y}`).join(' '));
const shown = computed(() => (active.value === null ? null : scored.value[active.value]));
</script>

<template>
    <figure class="flex gap-3">
        <div aria-hidden="true" class="flex h-52 flex-col justify-between text-right text-xs text-gray-500">
            <span v-for="step in [100, 75, 50, 25, 0]" :key="step" class="-my-2">{{ step }}%</span>
        </div>
        <div class="relative mx-3 h-52 min-w-0 flex-1" @mouseleave="active = null">
            <span
                v-for="step in [0, 25, 50, 75, 100]"
                :key="step"
                class="absolute inset-x-0 border-t border-gray-100"
                :style="{ top: `${step}%` }"
            />
            <svg
                aria-hidden="true"
                class="absolute inset-0 size-full overflow-visible"
                viewBox="0 0 100 100"
                preserveAspectRatio="none"
            >
                <path :d="line" fill="none" stroke="#0150fe" stroke-width="3" vector-effect="non-scaling-stroke" />
            </svg>
            <Link
                v-for="(dot, index) in scored"
                :key="dot.point.attempt_id"
                :href="`/results/${dot.point.attempt_id}`"
                :aria-label="`${dot.point.title}: ${persen(dot.score)}, ${waktu(dot.point.finished_at)}`"
                class="absolute flex size-8 -translate-1/2 items-center justify-center"
                :style="{ left: `${dot.x}%`, top: `${dot.y}%` }"
                @mouseenter="active = index"
                @focus="active = index"
                @blur="active = null"
                ><span class="size-3.5 rounded-full border-[3px] border-blue-600 bg-white"
            /></Link>
            <div
                v-if="shown"
                class="pointer-events-none absolute z-10 w-44 -translate-x-1/2 rounded-lg border border-gray-800 bg-white p-2 text-xs"
                :class="shown.y > 45 ? '-translate-y-full' : ''"
                :style="{
                    left: `clamp(76px, ${shown.x}%, calc(100% - 76px))`,
                    top: `calc(${shown.y}% + ${shown.y > 45 ? -18 : 18}px)`,
                }"
            >
                <p class="font-semibold">{{ shown.point.title }}</p>
                <p>{{ persen(shown.score) }}</p>
                <p class="text-gray-600">{{ waktu(shown.point.finished_at) }}</p>
            </div>
        </div>
    </figure>
</template>
