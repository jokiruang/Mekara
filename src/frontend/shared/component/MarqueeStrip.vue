<script setup lang="ts">
import AppIcon from '@/components/ui/AppIcon.vue';

const items = ['Pembahasan & Trik Cepat', 'Sekali Bayar', '5x Percobaan', 'Latihan & Simulasi'];
</script>

<template>
    <div class="overflow-hidden border-y-2 border-gray-800 bg-yellow-200 py-4 font-semibold">
        <div class="marquee flex w-max">
            <ul v-for="copy in 4" :key="copy" :aria-hidden="copy > 1" class="flex shrink-0">
                <li v-for="item in items" :key="item" class="flex items-center gap-5 pr-5 whitespace-nowrap">
                    {{ item }}<AppIcon name="award" :size="24" />
                </li>
            </ul>
        </div>
    </div>
</template>

<style scoped>
.marquee {
    animation: slide 30s linear infinite;
}
@keyframes slide {
    to {
        transform: translateX(-25%);
    }
}
</style>
