<script setup lang="ts">
import { usePopup } from '@/hooks/use-popup';
import { useSocials } from '@/hooks/use-socials';
import BrandLogo from '@/shared/component/BrandLogo.vue';
import FooterLink from './FooterLink.vue';
import { seriesName, seriesOrder } from './studentData';

defineProps<{ barOnly?: boolean; openLinks?: string[] }>();
const popup = usePopup();
const socials = useSocials();
</script>

<template>
    <footer>
        <div v-if="!barOnly" class="page flex flex-col gap-10 py-14 lg:flex-row lg:gap-24">
            <div class="flex max-w-[308px] flex-col gap-4">
                <BrandLogo />
                <p>Teman seperjuanganmu dalam mempersiapkan UTBK-SNBT dan meraih PTN impian.</p>
                <ul class="flex flex-wrap gap-3">
                    <li v-for="social in socials" :key="social.name">
                        <a
                            :href="social.href"
                            target="_blank"
                            rel="noopener"
                            :aria-label="`${social.name} Mekara`"
                            :title="social.name"
                            class="flex size-10 items-center justify-center rounded-lg bg-blue-50 text-blue-600 transition-colors duration-200 hover:bg-blue-600 hover:text-white"
                            ><span
                                aria-hidden="true"
                                class="size-5 bg-current"
                                :style="{ mask: `url(&quot;${social.icon}&quot;) center / contain no-repeat` }"
                        /></a>
                    </li>
                </ul>
            </div>
            <div class="grid flex-1 grid-cols-2 gap-8 sm:grid-cols-3">
                <nav aria-label="Paket belajar" class="flex flex-col gap-2">
                    <p class="mb-1 font-semibold">Paket Belajar</p>
                    <FooterLink
                        v-for="series in seriesOrder"
                        :key="series"
                        :href="`/catalog?seri=${series}`"
                        :open-links="openLinks"
                        >{{ seriesName(series) }}</FooterLink
                    >
                </nav>
                <nav aria-label="Bantuan" class="flex flex-col gap-2">
                    <p class="mb-1 font-semibold">Bantuan</p>
                    <FooterLink href="/#faq" :open-links="openLinks">Pertanyaan Umum (FAQ)</FooterLink>
                    <button type="button" class="text-left hover:text-blue-600" @click="popup.open('hubungi')">
                        Hubungi Kami
                    </button>
                </nav>
                <nav aria-label="Informasi" class="flex flex-col gap-2">
                    <p class="mb-1 font-semibold">Informasi</p>
                    <FooterLink href="/info/tentang" :open-links="openLinks">Tentang Mekara</FooterLink>
                    <FooterLink href="/info/syarat" :open-links="openLinks">Syarat &amp; Ketentuan</FooterLink>
                    <FooterLink href="/info/privasi" :open-links="openLinks">Kebijakan Privasi</FooterLink>
                </nav>
            </div>
        </div>
        <p class="bg-blue-800 px-4 py-7 text-center text-base font-semibold text-white">
            © 2026 Mekara SNBT | Seluruh Hak Cipta Dilindungi.
        </p>
    </footer>
</template>
