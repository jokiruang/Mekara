<script setup lang="ts">
import { computed, ref } from 'vue';
import { categoryLabel } from '@/lib/subtest';
import type { OwnedContent } from '@/repository/exam/dto';
import PillTabs from '@/shared/component/PillTabs.vue';
import CatalogInvite from '../component/CatalogInvite.vue';
import ContentCard from '../component/ContentCard.vue';
import EmptyTryouts from '../component/EmptyTryouts.vue';

const props = defineProps<{ contents: OwnedContent[]; maxAttempts: number }>();
const category = ref('');
const tabs = [
    { value: '', label: 'Semua' },
    ...Object.entries(categoryLabel).map(([value, label]) => ({ value, label })),
];
const shown = computed(() => props.contents.filter((item) => !category.value || item.category === category.value));
</script>

<template>
    <EmptyTryouts v-if="!contents.length" />
    <div v-else class="page flex flex-col gap-6 py-10">
        <div class="flex items-center justify-between">
            <h1 class="page-title">Paket Saya</h1>
            <p class="text-gray-600">{{ shown.length }} tryout</p>
        </div>
        <PillTabs v-model="category" :options="tabs" label="Jenis tryout" />
        <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
            <ContentCard v-for="content in shown" :key="content.id" :content="content" :max-attempts="maxAttempts" />
            <CatalogInvite />
        </div>
    </div>
</template>
