<script setup lang="ts">
import { router, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { usePopup } from '@/hooks/use-popup';
import { seriesName } from '@/layout/studentData';
import { rupiah } from '@/lib/format';
import { categoryLabel, subtestColor, subtestLabel } from '@/lib/subtest';
import { checkout } from '@/repository/store/action';
import type { StoreProduct } from '@/repository/store/dto';
import CheckItem from '@/shared/component/CheckItem.vue';
import ProblemList from '@/shared/component/ProblemList.vue';
import FavoriteButton from '../component/FavoriteButton.vue';
import { benefits } from '../data';

const props = defineProps<{ product: StoreProduct }>();
const page = usePage();
const popup = usePopup();
const signedIn = computed(() => page.props.auth.user?.role === 'user');
const busy = ref(false);
const problems = ref<string[]>([]);
// Satu kunci per kunjungan: klik ganda atau percobaan ulang tidak membuat order kedua.
const key = Array.from(crypto.getRandomValues(new Uint8Array(16)), (byte) => byte.toString(16).padStart(2, '0')).join(
    '',
);

async function buy() {
    busy.value = true;
    const result = await checkout(props.product.id, key);
    busy.value = false;
    problems.value = result.problems;
    if (result.ok) {
        router.visit(`/orders/${result.id}`);
    }
}
</script>

<template>
    <div class="page grid gap-6 py-10 lg:grid-cols-2">
        <div class="flex flex-col gap-6">
            <img
                v-if="product.banner_url"
                :src="product.banner_url"
                :alt="`Banner ${product.name}`"
                class="aspect-[2/1] w-full rounded-xl object-cover"
            />
            <section class="neo-card p-6">
                <h2 class="mb-6 text-2xl leading-tight font-semibold">Benefit yang kamu dapatkan</h2>
                <ul class="flex flex-col gap-3">
                    <CheckItem v-for="benefit in benefits(product)" :key="benefit">{{ benefit }}</CheckItem>
                </ul>
            </section>
        </div>
        <div class="flex flex-col gap-6">
            <div>
                <span class="neo-badge">{{ seriesName(product.series) }}</span>
                <h1 class="mt-4 text-2xl leading-tight font-semibold">{{ product.name }}</h1>
                <p class="mt-1 text-base text-gray-600">{{ product.summary }}</p>
            </div>
            <p class="flex items-baseline gap-2 text-[32px] leading-tight font-semibold">
                {{ product.price_idr ? rupiah(product.price_idr) : 'Gratis' }}
                <span v-if="product.price_idr" class="text-base font-medium text-gray-600">Sekali bayar</span>
            </p>
            <div class="flex gap-3">
                <NeoButton v-if="product.owned" href="/my-tryouts" icon="play" class="flex-1"
                    >Buka Paket Saya</NeoButton
                >
                <NeoButton v-else-if="!product.price_idr" :href="`/claim/${product.id}`" icon="play" class="flex-1"
                    >Klaim Gratis</NeoButton
                >
                <NeoButton v-else-if="!signedIn" icon="login" class="flex-1" @click="popup.open('masuk')"
                    >Masuk untuk Membeli</NeoButton
                >
                <NeoButton v-else icon="shopping-bag" class="flex-1" :busy="busy" @click="buy">Beli Sekarang</NeoButton>
                <FavoriteButton :product="product" />
            </div>
            <p v-if="product.owned && product.kind === 'bundle'" class="text-gray-600">
                Kamu sudah memiliki sebagian atau seluruh isi paket ini. Butuh bantuan? Hubungi Service Center.
            </p>
            <ProblemList :problems="problems" />
            <section v-if="product.description">
                <h2 class="text-2xl leading-tight font-semibold">Deskripsi Paket</h2>
                <p class="mt-1 text-base whitespace-pre-line text-gray-600">{{ product.description }}</p>
            </section>
            <section class="flex flex-col gap-3">
                <h2 class="text-2xl leading-tight font-semibold">Isi Paket</h2>
                <details
                    v-for="item in product.items"
                    :key="item.content_id"
                    :open="product.items.length === 1"
                    class="group rounded-lg border border-gray-100 px-4 py-3"
                >
                    <summary class="flex flex-wrap items-center justify-between gap-2 text-base font-medium">
                        <span>{{ item.title }} ({{ categoryLabel[item.category] }})</span>
                        <span class="text-gray-600"
                            >{{ item.question_count }} Soal | {{ item.duration_minutes }} Menit</span
                        >
                    </summary>
                    <ul class="mt-3 flex flex-col gap-2 border-t border-gray-100 pt-3">
                        <li v-for="subtest in item.subtests" :key="subtest" class="flex items-center gap-3 text-base">
                            <span class="size-4 rounded-full" :style="{ background: subtestColor[subtest] }" />{{
                                subtestLabel[subtest]
                            }}
                        </li>
                    </ul>
                </details>
            </section>
        </div>
    </div>
</template>
