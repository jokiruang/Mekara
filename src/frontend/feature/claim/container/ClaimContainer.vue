<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';
import BaseButton from '@/components/ui/BaseButton.vue';
import SidePanel from '@/components/ui/SidePanel.vue';
import { useListQuery } from '@/hooks/use-list-query';
import { useSidePanel } from '@/hooks/use-side-panel';
import { jam, tanggal } from '@/lib/format';
import { approveClaim, rejectClaim } from '@/repository/claim/action';
import type { ClaimRow } from '@/repository/claim/dto';
import DetailRow from '@/shared/component/DetailRow.vue';
import PageTitle from '@/shared/component/PageTitle.vue';
import ProblemList from '@/shared/component/ProblemList.vue';
import RowMenu from '@/shared/component/RowMenu.vue';
import StatusPill from '@/shared/component/StatusPill.vue';
import ConfirmDialog from '@/shared/reusable-confirm/ConfirmDialog.vue';
import ReFilterSelect from '@/shared/reusable-filter/ReFilterSelect.vue';
import ReSearchBar from '@/shared/reusable-search/ReSearchBar.vue';
import ReTable from '@/shared/reusable-table/ReTable.vue';
import type { ApiResult, Option, Paged } from '@/types';
import { claimColumns, statusLabel, statusOptions, statusTone } from '../data';

const props = defineProps<{ claims: Paged<ClaimRow>; filters: Record<string, string>; products: Option[] }>();
const { query, goTo } = useListQuery('/admin/claims', props.filters, ['claims']);
const panel = useSidePanel(() => props.claims.items);
const { current, hasNext, hasPrevious } = panel;

const rejecting = ref(false);
const busy = ref(false);
const problems = ref<string[]>([]);

function done(result: ApiResult) {
    rejecting.value = false;
    problems.value = result.problems;
    router.reload({ only: ['claims', 'pending_claims'] });
}

async function approve(id: number) {
    busy.value = true;
    done(await approveClaim(id));
    busy.value = false;
}

function show(index: number) {
    problems.value = [];
    panel.open(index);
}
</script>

<template>
    <PageTitle title="Free Claim" subtitle="Periksa bukti syarat klaim gratis lalu validasi atau tolak." />
    <ReTable :columns="claimColumns" :rows="claims" empty="Belum ada klaim yang cocok." @page="goTo">
        <template #toolbar>
            <ReSearchBar v-model="query.q" placeholder="Cari nama, email, atau ID klaim..." />
            <ReFilterSelect v-model="query.status" label="Status" :options="statusOptions" />
            <ReFilterSelect v-model="query.product" label="Produk" :options="products" />
        </template>
        <template #cell="{ row, column }">
            <template v-if="column === 'code'">{{ row.code }}</template>
            <template v-else-if="column === 'user'">{{ row.user_name }}</template>
            <template v-else-if="column === 'product'">{{ row.product_name }}</template>
            <template v-else-if="column === 'date'"
                >{{ tanggal(row.submitted_at) }}<span class="block text-xs">{{ jam(row.submitted_at) }}</span></template
            >
            <StatusPill v-else :tone="statusTone[row.status]">{{ statusLabel[row.status] }}</StatusPill>
        </template>
        <template #actions="{ row, index }">
            <RowMenu
                :label="`Aksi ${row.code}`"
                :actions="[{ label: 'Periksa bukti', icon: 'eye', run: () => show(index) }]"
            />
        </template>
    </ReTable>
    <SidePanel
        v-if="current"
        :title="current.user_name"
        :subtitle="current.code"
        :has-next="hasNext"
        :has-previous="hasPrevious"
        @close="panel.close"
        @next="panel.move(1)"
        @previous="panel.move(-1)"
    >
        <section class="card flex flex-col gap-3">
            <div class="flex items-center justify-between">
                <h3 class="card-title">Bukti Syarat</h3>
                <StatusPill :tone="statusTone[current.status]">{{ statusLabel[current.status] }}</StatusPill>
            </div>
            <div v-for="proof in current.proofs" :key="proof.id" class="flex flex-col gap-2">
                <p class="font-medium">{{ proof.label }}</p>
                <a
                    :href="proof.url"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="flex items-center gap-3 rounded-md border border-gray-100 p-3 hover:bg-gray-50"
                >
                    <span class="rounded-md border border-gray-100 bg-gray-50 px-2 py-1 text-xs font-medium"
                        >See File</span
                    >
                    Buka di tab baru
                </a>
            </div>
            <p v-if="current.proofs.length === 0" class="text-gray-400">
                File bukti sudah dihapus sesuai batas penyimpanan.
            </p>
            <dl class="flex flex-col gap-3 pt-2">
                <DetailRow label="Email">{{ current.user_email }}</DetailRow>
                <DetailRow label="Produk">{{ current.product_name }}</DetailRow>
                <DetailRow v-if="current.reviewed_by" label="Diperiksa oleh">{{ current.reviewed_by }}</DetailRow>
                <DetailRow v-if="current.reject_reason" label="Alasan ditolak">{{ current.reject_reason }}</DetailRow>
            </dl>
            <ProblemList :problems="problems" />
            <div v-if="current.status === 'pending_review'" class="flex justify-end gap-4">
                <BaseButton variant="outline" @click="rejecting = true">Tolak</BaseButton>
                <BaseButton :busy="busy" @click="approve(current.id)">Validasi</BaseButton>
            </div>
        </section>
        <ConfirmDialog
            v-if="rejecting"
            title="Tolak klaim"
            message="Alasan ini dilihat siswa, jadi tulis apa yang perlu diperbaiki. Siswa bisa mengirim klaim lagi."
            confirm-label="Tolak"
            with-reason
            danger
            :run="(reason) => rejectClaim(current?.id ?? 0, reason)"
            @close="rejecting = false"
            @done="done"
        />
    </SidePanel>
</template>
