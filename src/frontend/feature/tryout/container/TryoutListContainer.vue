<script setup lang="ts">
import { computed, ref } from 'vue';
import { Link } from '@inertiajs/vue3';
import { tanggal } from '@/lib/format';
import { categoryLabel } from '@/lib/subtest';
import type { Notice, OwnedContent } from '@/repository/exam/dto';
import type { StudentClaim } from '@/repository/store/dto';
import PillTabs from '@/shared/component/PillTabs.vue';
import CatalogInvite from '../component/CatalogInvite.vue';
import ContentCard from '../component/ContentCard.vue';
import EmptyTryouts from '../component/EmptyTryouts.vue';

const props = defineProps<{
    contents: OwnedContent[];
    maxAttempts: number;
    notices: Notice[];
    claim: StudentClaim | null;
}>();
const category = ref('');
const tabs = [
    { value: '', label: 'Semua' },
    ...Object.entries(categoryLabel).map(([value, label]) => ({ value, label })),
];
const shown = computed(() => props.contents.filter((item) => !category.value || item.category === category.value));
</script>

<template>
    <div v-if="notices.length || claim?.status === 'pending_review'" class="page flex flex-col gap-2 pt-6">
        <p v-if="claim?.status === 'pending_review'" class="rounded-lg bg-yellow-50 px-4 py-3 font-medium">
            Klaim {{ claim.product_name }} sedang divalidasi Admin, paling lama 24 jam.
        </p>
        <Link
            v-for="notice in notices.slice(0, 3)"
            :key="`${notice.kind}-${notice.at}`"
            :href="notice.href"
            class="flex flex-wrap justify-between gap-2 rounded-lg bg-blue-50 px-4 py-3 font-medium hover:bg-blue-100"
        >
            {{ notice.text }}<span class="text-gray-600">{{ tanggal(notice.at) }}</span>
        </Link>
    </div>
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
