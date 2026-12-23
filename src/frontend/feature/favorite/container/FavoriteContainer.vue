<script setup lang="ts">
import { ref } from 'vue';
import ProductBrowser from '@/feature/catalog/component/ProductBrowser.vue';
import ReviewCard from '@/feature/result/component/ReviewCard.vue';
import type { ReviewQuestion } from '@/repository/exam/dto';
import type { StoreProduct } from '@/repository/store/dto';
import PillTabs from '@/shared/component/PillTabs.vue';

defineProps<{ products: StoreProduct[]; groups: { title: string; questions: ReviewQuestion[] }[] }>();
const tab = ref('paket');
const tabs = [
    { value: 'paket', label: 'Paket Favorit' },
    { value: 'soal', label: 'Soal Favorit' },
];
</script>

<template>
    <div class="page flex flex-col gap-6 py-10">
        <h1 class="page-title">Favorit</h1>
        <div class="max-w-md"><PillTabs v-model="tab" :options="tabs" label="Jenis favorit" /></div>
        <ProductBrowser
            v-if="tab === 'paket'"
            :products="products"
            empty="Belum ada paket favorit. Tekan ikon bintang di katalog untuk menyimpannya."
        />
        <div v-else class="flex max-w-[960px] flex-col gap-8">
            <section v-for="group in groups" :key="group.title" class="flex flex-col gap-4">
                <h2 class="page-title">{{ group.title }}</h2>
                <ReviewCard
                    v-for="(question, index) in group.questions"
                    :key="question.id"
                    :question="question"
                    :heading="`Soal favorit ${index + 1}`"
                    hide-status
                />
            </section>
            <p v-if="!groups.length" class="py-16 text-center text-base text-gray-600">
                Belum ada soal favorit. Simpan soal dari halaman pembahasan.
            </p>
        </div>
    </div>
</template>
