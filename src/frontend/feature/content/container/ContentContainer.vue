<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import BaseButton from '@/components/ui/BaseButton.vue';
import IconButton from '@/components/ui/IconButton.vue';
import type { ContentRow } from '@/repository/content/dto';
import PageTitle from '@/shared/component/PageTitle.vue';
import ProblemList from '@/shared/component/ProblemList.vue';
import RowMenu from '@/shared/component/RowMenu.vue';
import StatusPill from '@/shared/component/StatusPill.vue';
import ConfirmDialog from '@/shared/reusable-confirm/ConfirmDialog.vue';
import ReFilterSelect from '@/shared/reusable-filter/ReFilterSelect.vue';
import ReSearchBar from '@/shared/reusable-search/ReSearchBar.vue';
import ReTable from '@/shared/reusable-table/ReTable.vue';
import type { Paged } from '@/types';
import {
    categoryLabel,
    categoryOptions,
    contentColumns,
    productOptions,
    statusLabel,
    statusOptions,
    statusTone,
} from '../data';
import { useControllerContent } from '../util/use-controller-content';

const props = defineProps<{ contents: Paged<ContentRow>; filters: Record<string, string> }>();
const { query, goTo, selected, problems, archiving, removal, actions, askRemoval, archive, remove, done } =
    useControllerContent(props.filters);
</script>

<template>
    <PageTitle title="Tryout Management" subtitle="Kelola konten tryout, subtes, soal, dan kesiapan rilis.">
        <BaseButton v-if="selected.length" variant="outline" icon="delete" @click="askRemoval">
            Hapus {{ selected.length }} dipilih
        </BaseButton>
        <IconButton
            icon="add"
            label="Buat tryout baru"
            tone="blue"
            size="lg"
            @click="router.visit('/admin/contents/create')"
        />
    </PageTitle>
    <ProblemList class="mb-4" :problems="problems" />
    <ReTable
        v-model:selected="selected"
        selectable
        :columns="contentColumns"
        :rows="contents"
        empty="Belum ada tryout yang cocok."
        @page="goTo"
    >
        <template #toolbar>
            <ReSearchBar v-model="query.q" placeholder="Cari nama atau kode tryout..." />
            <ReFilterSelect v-model="query.category" label="Kategori" :options="categoryOptions" />
            <ReFilterSelect v-model="query.status" label="Status" :options="statusOptions" />
            <ReFilterSelect v-model="query.product" label="Produk" :options="productOptions" />
        </template>
        <template #cell="{ row, column }">
            <template v-if="column === 'code'">{{ row.code }}</template>
            <template v-else-if="column === 'title'">{{ row.title }}</template>
            <template v-else-if="column === 'category'">{{ categoryLabel[row.category] }}</template>
            <template v-else-if="column === 'product'">{{ row.product ?? '-' }}</template>
            <template v-else-if="column === 'questions'">{{ row.question_count }}</template>
            <template v-else-if="column === 'duration'">{{ row.duration_minutes }} menit</template>
            <template v-else>
                <StatusPill :tone="statusTone[row.status]">{{ statusLabel[row.status] }}</StatusPill>
                <span v-if="row.revising" class="mt-1 block text-xs text-gray-400">ada revisi</span>
            </template>
        </template>
        <template #actions="{ row }"><RowMenu :label="`Aksi ${row.title}`" :actions="actions(row)" /></template>
    </ReTable>
    <ConfirmDialog
        v-if="archiving"
        title="Arsipkan konten"
        :message="`${archiving.title} tidak bisa diedit atau dimasukkan ke produk lagi. Siswa yang sudah punya akses tetap bisa mengerjakan.`"
        confirm-label="Arsipkan"
        danger
        :run="archive"
        @close="archiving = null"
        @done="done"
    />
    <ConfirmDialog
        v-if="removal"
        title="Hapus konten terpilih"
        :message="`${removal.deletable.length} akan dihapus permanen, ${removal.archivable.length} hanya bisa diarsipkan karena sudah Siap atau pernah dipakai.`"
        with-reason
        danger
        :run="remove"
        @close="removal = null"
        @done="done"
    >
        <div class="max-h-40 space-y-3 overflow-y-auto text-gray-600">
            <p v-if="removal.deletable.length"><strong>Dihapus:</strong> {{ removal.deletable.join(', ') }}</p>
            <p v-if="removal.archivable.length"><strong>Diarsipkan:</strong> {{ removal.archivable.join(', ') }}</p>
        </div>
    </ConfirmDialog>
</template>
