<script setup lang="ts">
import { computed, ref } from 'vue';

export interface Series {
    name: string;
    color: string;
    values: number[];
}

const props = defineProps<{ labels: string[]; series: Series[]; format: (value: number) => string }>();
const hovered = ref<number | null>(null);

const max = computed(() => Math.max(1, ...props.series.flatMap((line) => line.values)) * 1.1);
const x = (index: number) => (props.labels.length > 1 ? (index / (props.labels.length - 1)) * 100 : 50);
const y = (value: number) => 100 - (value / max.value) * 100;
const line = (values: number[]) =>
    values.map((value, index) => `${index ? 'L' : 'M'}${x(index)},${y(value)}`).join(' ');
const area = (values: number[]) => `${line(values)} L${x(values.length - 1)},100 L${x(0)},100 Z`;
// Label dijarangkan supaya tidak bertumpuk: paling banyak 4 di HP dan 12 di layar lebar.
function labelClass(index: number) {
    const fromEnd = props.labels.length - 1 - index;
    const wide = Math.ceil(props.labels.length / 12);
    const narrow = wide * Math.ceil(props.labels.length / wide / 4);
    return fromEnd % narrow === 0 ? '' : fromEnd % wide === 0 ? 'hidden sm:block' : 'hidden';
}
const gridLabel = (step: number) => props.format(Math.round((max.value * (4 - step)) / 4));
</script>

<template>
    <figure>
        <div v-if="series.length > 1" class="mb-4 flex flex-wrap gap-4 text-xs font-medium text-gray-600">
            <span v-for="item in series" :key="item.name" class="flex items-center gap-2">
                <span class="size-2.5 rounded-full" :style="{ background: item.color }" />{{ item.name }}
            </span>
        </div>
        <div class="flex gap-3">
            <div aria-hidden="true" class="flex h-48 flex-col justify-between text-right text-xs text-gray-400">
                <span v-for="step in 5" :key="step" class="-my-2 whitespace-nowrap">{{ gridLabel(step - 1) }}</span>
            </div>
            <div class="min-w-0 flex-1 px-2">
                <div class="relative h-48" @mouseleave="hovered = null">
                    <span
                        v-for="step in 5"
                        :key="step"
                        class="absolute inset-x-0 border-t border-gray-100"
                        :style="{ top: `${(step - 1) * 25}%` }"
                    />
                    <svg
                        aria-hidden="true"
                        class="absolute inset-0 size-full overflow-visible"
                        viewBox="0 0 100 100"
                        preserveAspectRatio="none"
                    >
                        <g v-for="item in series" :key="item.name">
                            <path :d="area(item.values)" :fill="item.color" fill-opacity="0.08" />
                            <path
                                :d="line(item.values)"
                                fill="none"
                                :stroke="item.color"
                                stroke-width="3"
                                stroke-linejoin="round"
                                vector-effect="non-scaling-stroke"
                            />
                        </g>
                    </svg>
                    <template v-for="item in series" :key="item.name">
                        <span
                            v-for="(value, index) in item.values"
                            :key="index"
                            class="absolute size-3.5 -translate-1/2 rounded-full border-[3px] bg-white"
                            :class="{ 'max-sm:hidden': labels.length > 15 }"
                            :style="{ left: `${x(index)}%`, top: `${y(value)}%`, borderColor: item.color }"
                        />
                    </template>
                    <div class="absolute inset-0 flex">
                        <button
                            v-for="(label, index) in labels"
                            :key="label"
                            type="button"
                            class="h-full flex-1 cursor-default"
                            :aria-label="`${label}: ${series.map((item) => `${item.name} ${format(item.values[index])}`).join(', ')}`"
                            @mouseenter="hovered = index"
                            @focus="hovered = index"
                            @blur="hovered = null"
                        />
                    </div>
                    <div
                        v-if="hovered !== null"
                        class="pointer-events-none absolute z-10 -translate-x-1/2 -translate-y-full rounded-md border border-gray-100 bg-white px-2 py-1 text-xs font-medium whitespace-nowrap shadow-md"
                        :style="{
                            left: `clamp(48px, ${x(hovered)}%, calc(100% - 48px))`,
                            top: `calc(${Math.min(...series.map((item) => y(item.values[hovered ?? 0])))}% - 12px)`,
                        }"
                    >
                        <p v-for="item in series" :key="item.name">
                            {{ format(item.values[hovered]) }} {{ series.length > 1 ? item.name : '' }}
                        </p>
                    </div>
                </div>
                <div aria-hidden="true" class="relative mt-3 h-9 text-xs font-medium text-gray-600">
                    <span
                        v-for="(label, index) in labels"
                        :key="label"
                        class="absolute w-10 -translate-x-1/2 text-center"
                        :class="labelClass(index)"
                        :style="{ left: `${x(index)}%` }"
                        >{{ label }}</span
                    >
                </div>
            </div>
        </div>
    </figure>
</template>
