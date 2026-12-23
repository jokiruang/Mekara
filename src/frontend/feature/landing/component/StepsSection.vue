<script setup lang="ts">
import { computed, useTemplateRef } from 'vue';
import sparkle from '@/assets/landing/sparkle.svg';
import star1 from '@/assets/landing/star-1.svg';
import star2 from '@/assets/landing/star-2.svg';
import star3 from '@/assets/landing/star-3.svg';
import star4 from '@/assets/landing/star-4.svg';
import star5 from '@/assets/landing/star-5.svg';
import star6 from '@/assets/landing/star-6.svg';
import AppIcon from '@/components/ui/AppIcon.vue';
import { useScrollProgress } from '@/hooks/use-scroll-progress';
import HighlightTitle from '@/shared/component/HighlightTitle.vue';
import { steps } from '../data';
import { stepLines } from '../stepLines';

// Posisi dalam bidang 1440 x 676 seperti di desain.
const stars = [
    { src: star1, left: 1281, top: 135, turn: 23.47 },
    { src: star2, left: 1280, top: 109, turn: 51.34 },
    { src: star3, left: 1315, top: 220, turn: -28.9 },
    { src: star4, left: 1255, top: 157, turn: -50.88 },
    { src: star5, left: 1350, top: 127, turn: -13.74 },
    { src: star6, left: 1364, top: 196, turn: 60.47 },
];
const sparkles = [
    [25, 331],
    [556, 69],
    [750, 112],
    [1147, 149],
    [1069, 44],
    [1032, 242],
    [888, 211],
    [912, 68],
    [626, 198],
    [81, 288],
    [306, 316],
    [70, 517],
    [374, 612],
    [532, 547],
    [719, 600],
    [893, 545],
    [1226, 612],
    [1384, 557],
    [1313, 424],
    [1395, 336],
    [1361, 36],
];
const places = ['lg:left-[144px] lg:top-[372px]', 'lg:left-[565px] lg:top-[300px]', 'lg:left-[986px] lg:top-[356px]'];

const section = useTemplateRef<HTMLElement>('section');
const list = useTemplateRef<HTMLElement>('list');
const { pinned } = useScrollProgress(section, list, { width: 1440, height: 676 });

// Bagian scroll [mulai, selesai] saat tiap elemen berubah kuning.
const timeline = computed(() =>
    pinned.value
        ? {
              steps: [
                  [0.04, 0.12],
                  [0.33, 0.41],
                  [0.62, 0.7],
              ],
              lines: [
                  [0.11, 0.34],
                  [0.4, 0.63],
                  [0.69, 0.89],
              ],
              stars: [0.87, 0.97],
          }
        : {
              steps: [
                  [0.02, 0.1],
                  [0.3, 0.38],
                  [0.6, 0.68],
              ],
              lines: [
                  [0.2, 0.3],
                  [0.5, 0.6],
                  [0.8, 0.9],
              ],
              stars: [0.9, 1],
          },
);
const during = (range: number[]) => ({
    '--t': `clamp(0, (var(--p) - ${range[0]}) / ${(range[1] - range[0]).toFixed(2)}, 1)`,
});
// Bintang kecil menyebar dari tengah bintang besar.
const burst = (star: (typeof stars)[number]) => ({
    ...during(timeline.value.stars),
    left: `${star.left}px`,
    top: `${star.top}px`,
    '--x': `${star.src === star1 ? 0 : 1307 - star.left}px`,
    '--y': `${star.src === star1 ? 0 : 161 - star.top}px`,
    '--r': `${star.turn}deg`,
    '--dim': star.src === star1 ? 0.35 : 0,
});
</script>

<template>
    <section id="panduan" ref="section" class="steps bg-blue-900 text-white lg:h-[320vh] motion-reduce:lg:h-auto">
        <div
            class="overflow-hidden bg-linear-to-b from-blue-900 to-[#001ea0] lg:sticky lg:top-0 lg:flex lg:h-svh lg:items-center lg:justify-center"
        >
            <div class="relative px-4 py-16 sm:px-6 lg:h-[676px] lg:w-[1440px] lg:shrink-0 lg:scale-(--stage) lg:p-0">
                <img
                    v-for="([left, top], index) in sparkles"
                    :key="`${left}-${top}`"
                    :src="sparkle"
                    alt=""
                    class="sparkle absolute hidden lg:block"
                    :style="{ left: `${left}px`, top: `${top}px`, '--depth': `${((index % 3) + 1) * -15}px` }"
                />
                <svg
                    aria-hidden="true"
                    viewBox="0 0 1440 676"
                    fill="none"
                    stroke-width="3"
                    stroke-linecap="round"
                    class="absolute inset-0 hidden size-full lg:block"
                >
                    <radialGradient id="step-glow">
                        <stop offset="0" stop-color="var(--color-yellow-200)" stop-opacity="0.95" />
                        <stop offset="0.35" stop-color="var(--color-yellow-200)" stop-opacity="0.45" />
                        <stop offset="1" stop-color="var(--color-yellow-200)" stop-opacity="0" />
                    </radialGradient>
                    <template v-for="(line, index) in stepLines" :key="index">
                        <mask :id="`step-line-${index}`" maskUnits="userSpaceOnUse" width="1440" height="676">
                            <path
                                :d="line.guide"
                                pathLength="1"
                                stroke="#fff"
                                stroke-width="30"
                                stroke-linecap="butt"
                                class="reveal"
                                :style="during(timeline.lines[index])"
                            />
                        </mask>
                        <g class="text-white/35">
                            <path :d="line.dashes" stroke="currentColor" />
                            <circle
                                v-for="[x, y] in line.dots"
                                :key="x"
                                :cx="x"
                                :cy="y"
                                r="8"
                                fill="currentColor"
                                stroke="none"
                            />
                        </g>
                        <g :mask="`url(#step-line-${index})`" class="text-yellow-200">
                            <path :d="line.guide" stroke="currentColor" stroke-width="26" stroke-opacity="0.1" />
                            <path :d="line.guide" stroke="currentColor" stroke-width="14" stroke-opacity="0.18" />
                            <path :d="line.dashes" stroke="currentColor" stroke-width="7" />
                            <circle
                                v-for="[x, y] in line.dots"
                                :key="x"
                                :cx="x"
                                :cy="y"
                                r="11"
                                fill="currentColor"
                                stroke="none"
                            />
                        </g>
                        <g
                            class="comet"
                            :style="{ ...during(timeline.lines[index]), offsetPath: `path('${line.guide}')` }"
                        >
                            <circle r="44" fill="url(#step-glow)" stroke="none" />
                            <circle r="9" fill="#fff" stroke="none" />
                        </g>
                    </template>
                </svg>
                <span
                    aria-hidden="true"
                    class="star-glow absolute top-[14px] left-[1160px] hidden size-[320px] lg:block"
                    :style="during(timeline.stars)"
                />
                <img
                    v-for="star in stars"
                    :key="star.left"
                    :src="star.src"
                    alt=""
                    class="star absolute hidden max-w-none lg:block"
                    :style="burst(star)"
                />
                <HighlightTitle
                    lead="Dari Latihan"
                    highlight="Jadi Evaluasi"
                    size="lg"
                    light
                    class="max-lg:mx-auto max-lg:items-center lg:absolute lg:top-20 lg:left-20"
                />
                <ol ref="list" class="mt-12 flex flex-col items-center lg:mt-0">
                    <li
                        v-for="(step, index) in steps"
                        :key="step.title"
                        class="flex max-w-[308px] flex-col items-center gap-6 text-center lg:absolute lg:items-start lg:text-left"
                        :class="places[index]"
                        :style="during(timeline.steps[index])"
                    >
                        <span
                            class="step-circle relative flex size-[100px] items-center justify-center rounded-full border-r-4 border-b-4 border-white/25 bg-white/15"
                        >
                            <span
                                class="step-fill absolute top-0 left-0 size-[100px] rounded-full border-r-4 border-b-4 border-white bg-yellow-200"
                            />
                            <AppIcon :name="step.icon" :size="40" class="step-icon relative" />
                        </span>
                        <div class="step-text">
                            <h3 class="step-title text-2xl leading-tight font-semibold">{{ step.title }}</h3>
                            <p class="mt-1 text-base">{{ step.text }}</p>
                        </div>
                        <svg
                            aria-hidden="true"
                            width="8"
                            height="72"
                            viewBox="-2 -2 8 76"
                            class="mb-6 lg:hidden"
                            :style="during(timeline.lines[index])"
                        >
                            <path
                                d="M2 2V72"
                                stroke="#fff"
                                stroke-opacity="0.35"
                                stroke-width="3"
                                stroke-linecap="round"
                                stroke-dasharray="8 10"
                            />
                            <path
                                d="M2 2V72"
                                stroke="var(--color-yellow-200)"
                                stroke-width="7"
                                stroke-linecap="round"
                                stroke-dasharray="8 10"
                                class="drop"
                            />
                        </svg>
                    </li>
                    <li aria-hidden="true" class="lg:hidden" :style="during(timeline.stars)">
                        <img :src="star1" alt="" class="star" />
                    </li>
                </ol>
            </div>
        </div>
    </section>
</template>

<style scoped>
.steps {
    --p: 0;
    --stage: 1;
}

.sparkle {
    translate: 0 calc(var(--p) * var(--depth));
}

.reveal {
    stroke-dasharray: 1 2;
    stroke-dashoffset: calc(1.005 - var(--t) * 1.005);
}

.drop {
    clip-path: inset(0 0 calc(100% - var(--t) * 100%) 0);
}

.comet {
    offset-distance: calc(var(--t) * 100%);
    offset-rotate: 0deg;
    opacity: calc(6 * sin(var(--t) * 180deg));
}

.step-circle {
    --glow: color-mix(in srgb, var(--color-yellow-200) calc(var(--t) * 60%), transparent);
    scale: calc(1 + 0.22 * sin(var(--t) * 180deg));
    box-shadow:
        0 0 calc(var(--t) * 28px) var(--glow),
        0 0 calc(var(--t) * 80px) var(--glow);
}

/* Riak cahaya saat garis sampai di lingkaran. */
.step-circle::after {
    content: '';
    position: absolute;
    inset: 0;
    border: 4px solid var(--color-yellow-200);
    border-radius: 50%;
    scale: calc(1 + var(--t) * 1.1);
    opacity: calc(sin(var(--t) * 180deg));
}

.step-icon {
    color: color-mix(in srgb, var(--color-gray-800) calc(var(--t) * 100%), white);
}

.step-title {
    color: color-mix(in srgb, var(--color-yellow-200) calc(var(--t) * 100%), white);
}

.star-glow {
    background: radial-gradient(closest-side, var(--color-yellow-200), transparent);
    opacity: calc(var(--t) * 0.45);
    scale: calc(0.4 + var(--t) * 0.6);
}

/* Kuning meleber dari sisi datangnya garis. */
.step-fill {
    clip-path: circle(calc(var(--t) * 130%) at 50% 0);
}

.step-text {
    opacity: calc(0.6 + var(--t) * 0.4);
}

.star {
    opacity: calc(var(--dim, 0.35) + var(--t) * (1 - var(--dim, 0.35)));
    filter: grayscale(calc(1 - var(--t)));
    transform: translate(calc(var(--x, 0px) * (1 - var(--t))), calc(var(--y, 0px) * (1 - var(--t))))
        rotate(calc(var(--r, 0deg) - (1 - var(--t)) * 120deg))
        scale(calc(0.6 + var(--t) * 0.4 + 0.25 * sin(var(--t) * 180deg)));
}

@media (min-width: 64rem) {
    .step-fill {
        clip-path: circle(calc(var(--t) * 130%) at 0 45%);
    }
}
</style>
