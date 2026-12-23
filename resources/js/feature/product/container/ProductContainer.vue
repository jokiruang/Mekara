<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import IconButton from '@/components/ui/IconButton.vue';
import { rupiah } from '@/lib/format';
import type { ProductRow } from '@/repository/product/dto';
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
    kindOptions,
    productColumns,
    seriesLabel,
    seriesOptions,
    statusLabel,
    statusOptions,
    statusTone,
} from '../data';
import { useControllerProduct } from '../util/use-controller-product';

const props = defineProps<{ products: Paged<ProductRow>; filters: Record<string, string> }>();
const { query, goTo, problems, archiving, actions, done, archive } = useControllerProduct(props.filters);
</script>

<template>
    <PageTitle
        title="Product List"
        subtitle="Katalog satuan dan paket. Harga transaksi tetap memakai snapshot pada waktu checkout."
    >
        <IconButton
            icon="add"
            label="Buat produk baru"
            tone="blue"
            size="lg"
            @click="router.visit('/admin/superadmin/products/create')"
        />
    </PageTitle>
    <ProblemList class="mb-4" :problems="problems" />
    <ReTable :columns="productColumns" :rows="products" empty="Belum ada produk yang cocok." @page="goTo">
        <template #toolbar>
            <ReSearchBar v-model="query.q" placeholder="Cari produk" />
            <ReFilterSelect v-model="query.kind" label="Jenis" :options="kindOptions" />
            <ReFilterSelect v-model="query.series" label="Seri" :options="seriesOptions" />
            <ReFilterSelect v-model="query.status" label="Status" :options="statusOptions" />
        </template>
        <template #cell="{ row, column }">
            <template v-if="column === 'code'">{{ row.code }}</template>
            <template v-else-if="column === 'name'">{{ row.name }}</template>
            <template v-else-if="column === 'kind'">{{ row.kind === 'single' ? 'Satuan' : 'Paket' }}</template>
            <template v-else-if="column === 'series'">{{ seriesLabel[row.series] ?? row.series }}</template>
            <template v-else-if="column === 'items'">{{ row.item_count }}</template>
            <template v-else-if="column === 'price'">{{ rupiah(row.price_idr) }}</template>
            <StatusPill v-else :tone="statusTone[row.status]">{{ statusLabel[row.status] }}</StatusPill>
        </template>
        <template #actions="{ row }"><RowMenu :label="`Aksi ${row.name}`" :actions="actions(row)" /></template>
    </ReTable>
    <ConfirmDialog
        v-if="archiving"
        title="Arsipkan produk"
        :message="`${archiving.name} hilang dari katalog. Pembeli lama tetap punya akses.`"
        confirm-label="Arsipkan"
        danger
        :run="archive"
        @close="archiving = null"
        @done="done"
    />
</template>
