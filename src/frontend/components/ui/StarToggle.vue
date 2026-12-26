<script setup lang="ts">
import { nextTick, ref } from 'vue';

const props = defineProps<{ active: boolean; label: string }>();
const emit = defineEmits<{ toggle: [] }>();

const star =
    'M6.354 5.333 8.688 2.313c.166-.223.364-.386.594-.49a1.72 1.72 0 0 1 1.437 0c.23.105.428.268.594.49l2.333 3.02 3.542 1.188c.36.11.645.316.854.615.208.299.312.628.312.989 0 .167-.024.333-.073.5a1.6 1.6 0 0 1-.24.48l-2.291 3.25.083 3.416c.014.486-.146.896-.479 1.23-.333.332-.722.499-1.167.499-.027 0-.18-.02-.458-.063L10 16.396l-3.73 1.041a.8.8 0 0 1-.228.053 2.6 2.6 0 0 1-.23.01c-.444 0-.833-.167-1.166-.5a1.63 1.63 0 0 1-.48-1.23l.084-3.437-2.27-3.229a1.6 1.6 0 0 1-.24-.48 1.8 1.8 0 0 1-.073-.5c0-.346.1-.669.302-.967.202-.299.483-.51.844-.636z';
const confetti = ['#ffc830', '#ff3d33', '#0150fe', '#12a573', '#ffc830', '#fe6e02', '#0150fe', '#8f5cf0'];

// Bertambah tiap klik supaya animasinya selalu mulai dari awal, juga saat diklik cepat berkali-kali.
const round = ref(0);

async function press() {
    // Tombol bisa ditolak, misalnya karena belum login. Yang dirayakan hanya klik yang benar-benar mengubah status.
    const before = props.active;
    emit('toggle');
    await nextTick();
    if (props.active !== before) {
        round.value++;
    }
}
</script>

<template>
    <button
        type="button"
        :aria-label="label"
        :aria-pressed="active"
        class="star-toggle relative flex shrink-0 items-center justify-center rounded-lg border border-r-2 border-b-2 border-gray-800 bg-white hover:bg-yellow-50"
        @click="press"
    >
        <span v-if="active && round" :key="round" aria-hidden="true" class="pointer-events-none absolute inset-0">
            <span class="star-ring" />
            <span
                v-for="(color, index) in confetti"
                :key="index"
                class="star-bit"
                :class="{ 'star-dot': index % 2 }"
                :style="{ '--angle': `${index * 45 + 22}deg`, '--far': index % 2 ? '30px' : '40px', color }"
            >
                <svg v-if="index % 2 === 0" viewBox="0 0 20 20" fill="currentColor"><path :d="star" /></svg>
            </span>
        </span>
        <svg
            :key="`star-${round}`"
            aria-hidden="true"
            viewBox="0 0 20 20"
            class="star-body"
            :class="[active ? 'is-on' : 'is-off', { 'is-moving': round }]"
        >
            <path :d="star" stroke-width="1.5" stroke-linejoin="round" class="star-shape" />
            <g v-if="active" class="star-face">
                <g class="star-eyes" fill="#242424">
                    <circle cx="7.9" cy="9.2" r=".85" />
                    <circle cx="12.1" cy="9.2" r=".85" />
                </g>
                <path
                    d="M8.3 11.3q1.7 1.9 3.4 0"
                    fill="none"
                    stroke="#242424"
                    stroke-width=".95"
                    stroke-linecap="round"
                />
                <g fill="#ff7b75" opacity=".75">
                    <circle cx="6.3" cy="11" r=".75" />
                    <circle cx="13.7" cy="11" r=".75" />
                </g>
            </g>
        </svg>
    </button>
</template>

<style scoped>
.star-toggle {
    transition:
        scale 0.35s var(--ease-out-back),
        background-color 0.2s var(--ease-in-out);
}

.star-toggle:active {
    scale: 0.88;
}

.star-body {
    width: 26px;
    height: 26px;
    overflow: visible;
    transform-origin: 50% 60%;
}

.star-shape {
    fill: transparent;
    stroke: var(--color-gray-800);
    transition: fill 0.2s;
}

.is-on .star-shape {
    fill: var(--color-yellow-200);
}

.star-face,
.star-eyes {
    transform-box: fill-box;
    transform-origin: center;
}

.star-eyes {
    animation: star-blink 4s 1.5s infinite;
}

.is-on.is-moving {
    animation: star-jump 0.9s ease-in-out;
}

.is-on.is-moving .star-face {
    animation: star-peek 0.3s 0.45s var(--ease-out-back) backwards;
}

.is-off.is-moving {
    animation: star-sigh 0.55s var(--ease-in-out);
}

@media (hover: hover) {
    .star-toggle:hover .star-body:not(.is-moving) {
        animation: star-wiggle 0.6s var(--ease-in-out);
    }
}

.star-ring {
    position: absolute;
    inset: 4px;
    border: 3px solid var(--color-yellow-200);
    border-radius: 999px;
    opacity: 0;
    animation: star-ring 0.5s 0.32s var(--ease-out-circ);
}

.star-bit {
    position: absolute;
    top: 50%;
    left: 50%;
    width: 11px;
    height: 11px;
    margin: -5.5px;
    opacity: 0;
    animation: star-fly 0.75s 0.34s var(--ease-out-circ);
}

.star-dot {
    width: 6px;
    height: 6px;
    margin: -3px;
    border-radius: 999px;
    background: currentColor;
}

@media (prefers-reduced-motion: reduce) {
    .star-eyes {
        animation: none;
    }
}

/* Jongkok, lompat sambil berputar, mendarat gepeng, lalu memantul kecil. */
@keyframes star-jump {
    0% {
        transform: none;
    }
    14% {
        transform: translateY(3px) scale(1.25, 0.7);
        animation-timing-function: ease-out;
    }
    36% {
        transform: translateY(-17px) rotate(200deg) scale(0.92, 1.18);
        animation-timing-function: ease-in;
    }
    54% {
        transform: translateY(0) rotate(360deg) scale(1);
    }
    62% {
        transform: translateY(3px) rotate(360deg) scale(1.32, 0.72);
    }
    76% {
        transform: translateY(-5px) rotate(360deg) scale(0.92, 1.12);
    }
    88% {
        transform: translateY(1px) rotate(360deg) scale(1.08, 0.94);
    }
    100% {
        transform: rotate(360deg);
    }
}

@keyframes star-sigh {
    25% {
        transform: rotate(-16deg) scale(0.9);
    }
    50% {
        transform: translateY(3px) rotate(12deg) scale(0.78);
    }
    75% {
        transform: rotate(-6deg) scale(1.06);
    }
}

@keyframes star-wiggle {
    25% {
        transform: rotate(-14deg) scale(1.1);
    }
    55% {
        transform: rotate(11deg) scale(1.1);
    }
    80% {
        transform: rotate(-5deg);
    }
}

@keyframes star-peek {
    from {
        opacity: 0;
        transform: scale(0);
    }
}

@keyframes star-blink {
    0%,
    92%,
    100% {
        transform: none;
    }
    96% {
        transform: scaleY(0.1);
    }
}

@keyframes star-ring {
    from {
        opacity: 0.9;
        scale: 0.5;
    }
    to {
        opacity: 0;
        scale: 1.7;
    }
}

@keyframes star-fly {
    from {
        opacity: 1;
        transform: rotate(var(--angle)) translateX(8px) scale(0.3);
    }
    60% {
        opacity: 1;
    }
    to {
        opacity: 0;
        transform: rotate(calc(var(--angle) + 30deg)) translateX(var(--far)) rotate(180deg) scale(1);
    }
}
</style>
