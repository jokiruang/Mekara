<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';
import BaseButton from '@/components/ui/BaseButton.vue';
import SidePanel from '@/components/ui/SidePanel.vue';
import { useListQuery } from '@/hooks/use-list-query';
import { useSidePanel } from '@/hooks/use-side-panel';
import { jam, rupiah, tanggal, waktu } from '@/lib/format';
import { recheckPayment } from '@/repository/transaction/action';
import type { TransactionRow } from '@/repository/transaction/dto';
import DetailRow from '@/shared/component/DetailRow.vue';
import PageTitle from '@/shared/component/PageTitle.vue';
import ProblemList from '@/shared/component/ProblemList.vue';
import RowMenu from '@/shared/component/RowMenu.vue';
import StatusPill from '@/shared/component/StatusPill.vue';
import ExportButton from '@/shared/export/ExportButton.vue';
import ReDateFilter from '@/shared/reusable-filter/ReDateFilter.vue';
import ReFilterSelect from '@/shared/reusable-filter/ReFilterSelect.vue';
import ReSearchBar from '@/shared/reusable-search/ReSearchBar.vue';
import ReTable from '@/shared/reusable-table/ReTable.vue';
import type { ApiResult, Option, Paged } from '@/types';
import FeeImportDialog from '../component/FeeImportDialog.vue';
import RefundDialog from '../component/RefundDialog.vue';
import { accessLabel, statusLabel, statusOptions, statusTone, transactionColumns } from '../data';

const props = defineProps<{
    transactions: Paged<TransactionRow>;
    filters: Record<string, string>;
    products: Option[];
}>();
const { query, goTo } = useListQuery('/admin/superadmin/transactions', props.filters, ['transactions']);
const panel = useSidePanel(() => props.transactions.items);
const { current, hasNext, hasPrevious } = panel;

const refunding = ref(false);
const importing = ref(false);
const busy = ref(false);
const problems = ref<string[]>([]);

function done(result: ApiResult) {
    refunding.value = false;
    problems.value = result.problems;
    router.reload({ only: ['transactions'] });
}

async function recheck(id: number) {
    busy.value = true;
    done(await recheckPayment(id));
    busy.value = false;
}

function show(index: number) {
    problems.value = [];
    panel.open(index);
}
</script>

<template>
    <PageTitle
        title="Transactions"
        subtitle="Pusat transaksi, snapshot harga, status pembayaran, hak akses, dan struk."
    >
        <BaseButton variant="outline" icon="download" @click="importing = true">Import Biaya</BaseButton>
        <ExportButton kind="transactions" :filters="query" />
    </PageTitle>
    <ReTable :columns="transactionColumns" :rows="transactions" empty="Belum ada transaksi yang cocok." @page="goTo">
        <template #toolbar>
            <ReSearchBar v-model="query.q" placeholder="Cari Data" />
            <ReFilterSelect v-model="query.product" label="Produk" :options="products" />
            <ReFilterSelect v-model="query.status" label="Status" :options="statusOptions" />
            <ReDateFilter v-model="query.from" label="Mulai" />
            <ReDateFilter v-model="query.to" label="Akhir" />
        </template>
        <template #cell="{ row, column }">
            <template v-if="column === 'invoice'">{{ row.invoice }}</template>
            <template v-else-if="column === 'user'">{{ row.user_name }}</template>
            <template v-else-if="column === 'product'">{{ row.product_name }}</template>
            <template v-else-if="column === 'amount'">{{ rupiah(row.amount_idr) }}</template>
            <template v-else-if="column === 'date'"
                >{{ tanggal(row.created_at) }}<span class="block text-xs">{{ jam(row.created_at) }}</span></template
            >
            <StatusPill v-else :tone="statusTone[row.status]">{{ statusLabel[row.status] }}</StatusPill>
        </template>
        <template #actions="{ row, index }">
            <RowMenu
                :label="`Aksi ${row.invoice}`"
                :actions="[{ label: 'Lihat detail', icon: 'eye', run: () => show(index) }]"
            />
        </template>
    </ReTable>
    <SidePanel
        v-if="current"
        :title="current.user_name"
        :subtitle="current.invoice"
        :has-next="hasNext"
        :has-previous="hasPrevious"
        @close="panel.close"
        @next="panel.move(1)"
        @previous="panel.move(-1)"
    >
        <section class="card flex flex-col gap-3">
            <div class="flex items-center justify-between">
                <h3 class="card-title">Invoice</h3>
                <StatusPill :tone="statusTone[current.status]">{{ statusLabel[current.status] }}</StatusPill>
            </div>
            <dl class="flex flex-col gap-3">
                <DetailRow label="Email">{{ current.user_email }}</DetailRow>
                <DetailRow label="Produk">{{ current.product_name }}</DetailRow>
                <DetailRow label="Harga">{{ rupiah(current.amount_idr) }}</DetailRow>
                <DetailRow label="Biaya gateway">{{
                    current.fee_idr === null ? 'Belum tersedia' : rupiah(current.fee_idr)
                }}</DetailRow>
                <DetailRow v-if="current.refunded_idr" label="Sudah direfund">{{
                    rupiah(current.refunded_idr)
                }}</DetailRow>
                <DetailRow label="Dibuat">{{ waktu(current.created_at) }}</DetailRow>
                <DetailRow label="Dibayar">{{ waktu(current.paid_at) }}</DetailRow>
                <DetailRow label="Hak akses">{{ accessLabel[current.access_status] }}</DetailRow>
                <DetailRow label="Referensi Midtrans">{{ current.provider_reference ?? '-' }}</DetailRow>
            </dl>
            <ProblemList :problems="problems" />
            <div class="flex justify-end gap-4">
                <BaseButton variant="outline" icon="refresh" :busy="busy" @click="recheck(current.id)"
                    >Cek ke Midtrans</BaseButton
                >
                <BaseButton
                    v-if="current.status === 'paid' || current.status === 'partial_refund'"
                    variant="danger"
                    @click="refunding = true"
                >
                    Refund
                </BaseButton>
            </div>
        </section>
        <RefundDialog v-if="refunding" :transaction="current" @close="refunding = false" @done="done" />
    </SidePanel>
    <FeeImportDialog
        v-if="importing"
        @close="importing = false"
        @done="((importing = false), router.reload({ only: ['transactions'] }))"
    />
</template>
