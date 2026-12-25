<script setup lang="ts">
import { computed } from 'vue';
import mascot from '@/assets/landing/hero-mascot.svg';
import flower from '@/assets/landing/flower-dark.svg';
import NeoButton from '@/components/ui/NeoButton.vue';
import ProductCard from '@/feature/catalog/component/ProductCard.vue';
import type { StoreProduct } from '@/repository/store/dto';
import AnimatedMascot from '@/shared/component/AnimatedMascot.vue';
import HighlightTitle from '@/shared/component/HighlightTitle.vue';
import MarqueeStrip from '@/shared/component/MarqueeStrip.vue';
import FaqList from '../component/FaqList.vue';
import StepsSection from '../component/StepsSection.vue';

const props = defineProps<{ products: StoreProduct[] }>();
const featured = computed(() => props.products.slice(0, 3));
const free = computed(() => props.products.find((product) => product.price_idr === 0));
</script>

<template>
    <section class="relative overflow-hidden bg-linear-to-b from-blue-600 to-[#013098] text-white">
        <img :src="flower" alt="" class="pointer-events-none absolute top-[242px] -left-[190px] max-w-none" />
        <img :src="flower" alt="" class="pointer-events-none absolute -top-[195px] left-[calc(75%+11px)] max-w-none" />
        <div class="page relative grid items-end gap-8 pt-16 lg:h-[640px] lg:grid-cols-2 lg:pt-0">
            <div class="flex max-w-[500px] flex-col gap-8 lg:self-center">
                <div class="flex flex-col gap-4">
                    <h1 class="flex flex-col gap-3 text-[42px] leading-[1.2] font-bold tracking-tight sm:text-[60px]">
                        Lebih Siap,
                        <span
                            class="w-fit rounded-xl border-r-4 border-b-4 border-gray-800 bg-yellow-200 px-6 py-3 text-gray-800"
                            >Lebih Dekat.</span
                        >
                    </h1>
                    <p class="text-base font-medium">
                        Latihan, simulasi ujian, dan pembahasan yang bisa kamu ulang. Mulai dari satu sesi dan kenali
                        progresmu di tiap subtes.
                    </p>
                </div>
                <div class="flex flex-wrap gap-4">
                    <NeoButton
                        :href="free ? `/catalog/${free.id}` : '/catalog'"
                        variant="yellow"
                        icon="play"
                        class="w-40"
                        >Mulai gratis</NeoButton
                    >
                    <NeoButton href="/catalog" variant="white" icon="shopping-bag" class="w-40 px-3!"
                        >Jelajahi Katalog</NeoButton
                    >
                </div>
            </div>
            <div class="relative mx-auto w-full max-w-[648px] translate-y-6 lg:translate-y-14">
                <AnimatedMascot
                    :src="mascot"
                    alt="Berang-berang Mekara memakai toga wisuda"
                    :width="664"
                    :height="628"
                    class="w-[102.5%]"
                />
            </div>
        </div>
    </section>
    <MarqueeStrip />

    <section class="page py-24">
        <div class="mb-14 flex flex-col items-center gap-8 lg:relative">
            <HighlightTitle lead="Pilih Ritme" highlight="Belajarmu!" tone="blue" size="lg" class="items-center" />
            <NeoButton href="/catalog" icon="shopping-bag" class="lg:absolute lg:right-0 lg:bottom-0"
                >Lihat Semua Katalog</NeoButton
            >
        </div>
        <div v-if="featured.length" class="grid gap-x-4 gap-y-12 md:grid-cols-2 xl:grid-cols-3">
            <ProductCard v-for="product in featured" :key="product.id" :product="product" />
        </div>
        <p v-else class="text-center text-base text-gray-600">Paket belajar segera hadir.</p>
    </section>

    <StepsSection />

    <section
        id="faq"
        class="page flex scroll-mt-4 flex-col items-center gap-10 py-24 lg:flex-row lg:justify-center lg:gap-28"
    >
        <HighlightTitle lead="Pertanyaan" highlight="Umum" tone="blue" size="lg" />
        <FaqList />
    </section>
</template>
