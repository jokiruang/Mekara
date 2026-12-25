<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import flower from '@/assets/landing/flower-dark.svg';
import NeoButton from '@/components/ui/NeoButton.vue';
import { usePopup } from '@/hooks/use-popup';
import type { StoreProduct } from '@/repository/store/dto';
import HighlightTitle from '@/shared/component/HighlightTitle.vue';
import MarqueeStrip from '@/shared/component/MarqueeStrip.vue';
import ProductBrowser from '../component/ProductBrowser.vue';

defineProps<{ products: StoreProduct[] }>();
const page = usePage();
const popup = usePopup();
const series = computed(() => new URLSearchParams(page.url.split('?')[1]).get('seri') ?? '');
</script>

<template>
    <section class="relative overflow-hidden bg-linear-to-b from-blue-600 to-[#013098] py-20 text-white">
        <img :src="flower" alt="" class="pointer-events-none absolute top-24 -left-[190px] max-w-none" />
        <img :src="flower" alt="" class="pointer-events-none absolute -top-[195px] left-[calc(75%+11px)] max-w-none" />
        <div class="page relative flex flex-col items-center gap-4 text-center">
            <HighlightTitle lead="Katalog" highlight="Paket Belajar" size="lg" class="items-center" />
            <p class="text-base font-medium">Pilih paket yang paling cocok dengan ritme belajarmu.</p>
        </div>
    </section>
    <MarqueeStrip />
    <div class="page py-16">
        <ProductBrowser :products="products" :initial-series="series" empty="Belum ada paket yang cocok." />
        <section
            class="mt-20 flex flex-col items-start gap-8 rounded-xl bg-linear-to-b from-blue-900 to-[#001ea0] p-8 text-white lg:flex-row lg:items-center lg:justify-between lg:p-12"
        >
            <HighlightTitle lead="Masih Bingung" highlight="Pilih Paketnya?" light />
            <p class="max-w-md text-base">
                Cek pertanyaan yang sering ditanyakan atau hubungi tim Mekara untuk rekomendasi paket yang sesuai.
            </p>
            <div class="flex flex-wrap gap-4">
                <NeoButton href="/#faq" external variant="white">Lihat FAQ</NeoButton>
                <NeoButton variant="yellow" icon="support" @click="popup.open('hubungi')">Hubungi Kami</NeoButton>
            </div>
        </section>
    </div>
</template>
