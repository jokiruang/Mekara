<script setup lang="ts">
import { router, usePage } from '@inertiajs/vue3';
import { ref } from 'vue';
import IconButton from '@/components/ui/IconButton.vue';
import { useListQuery } from '@/hooks/use-list-query';
import { waktu } from '@/lib/format';
import { revokeAccess } from '@/repository/access/action';
import type { AccessRow } from '@/repository/access/dto';
import PageTitle from '@/shared/component/PageTitle.vue';
import RowMenu from '@/shared/component/RowMenu.vue';
import StatusPill from '@/shared/component/StatusPill.vue';
import ConfirmDialog from '@/shared/reusable-confirm/ConfirmDialog.vue';
import ReFilterSelect from '@/shared/reusable-filter/ReFilterSelect.vue';
import ReSearchBar from '@/shared/reusable-search/ReSearchBar.vue';
import ReTable from '@/shared/reusable-table/ReTable.vue';
import type { Option, Paged } from '@/types';
import GrantDialog from '../component/GrantDialog.vue';
import { accessColumns, sourceLabel, sourceOptions, statusOptions } from '../data';

const props = defineProps<{
    entitlements: Paged<AccessRow>;
    filters: Record<string, string>;
    products: Option[];
    contents: Option[];
}>();
const { query, goTo } = useListQuery('/admin/access', props.filters, ['entitlements']);
const granting = ref(false);
const revoking = ref<AccessRow | null>(null);
const isSuperadmin = usePage().props.auth.user?.role === 'SuperAdmin';

const canRevoke = (row: AccessRow) => !row.revoked_at && (row.source === 'manual' || isSuperadmin);

function done() {
    granting.value = false;
    revoking.value = null;
    router.reload({ only: ['entitlements'] });
}
</script>

<template>
    <PageTitle
        title="Tryout Access"
        subtitle="Beri atau cabut akses konten siswa. Akses dari pembelian hanya bisa dicabut Superadmin."
    >
        <IconButton icon="add" label="Beri akses" tone="blue" size="lg" @click="granting = true" />
    </PageTitle>
    <ReTable :columns="accessColumns" :rows="entitlements" empty="Belum ada akses yang cocok." @page="goTo">
        <template #toolbar>
            <ReSearchBar v-model="query.q" placeholder="Cari nama, email, atau konten..." />
            <ReFilterSelect v-model="query.source" label="Sumber" :options="sourceOptions" />
            <ReFilterSelect v-model="query.status" label="Status" :options="statusOptions" />
        </template>
        <template #cell="{ row, column }">
            <template v-if="column === 'user'"
                >{{ row.user_name }}<span class="block text-xs">{{ row.user_email }}</span></template
            >
            <template v-else-if="column === 'content'"
                >{{ row.content_title }}<span class="block text-xs">{{ row.content_code }}</span></template
            >
            <template v-else-if="column === 'source'">{{ sourceLabel[row.source] }}</template>
            <template v-else-if="column === 'date'">
                {{ waktu(row.created_at) }}
                <span v-if="row.granted_by" class="block text-xs">oleh {{ row.granted_by }}</span>
            </template>
            <StatusPill
                v-else
                :tone="row.revoked_at ? 'red' : 'blue'"
                :title="row.revoke_reason ?? row.reason ?? undefined"
            >
                {{ row.revoked_at ? 'Dicabut' : 'Aktif' }}
            </StatusPill>
        </template>
        <template #actions="{ row }">
            <RowMenu
                v-if="canRevoke(row)"
                :label="`Aksi akses ${row.user_name}`"
                :actions="[{ label: 'Cabut akses', icon: 'close', danger: true, run: () => (revoking = row) }]"
            />
        </template>
    </ReTable>
    <GrantDialog v-if="granting" :products="products" :contents="contents" @close="granting = false" @done="done" />
    <ConfirmDialog
        v-if="revoking"
        title="Cabut akses"
        :message="`Sumber akses ${sourceLabel[revoking.source].toLowerCase()} ${revoking.user_name} ke ${revoking.content_title} dicabut. Sumber lain, kalau ada, tetap berlaku.`"
        confirm-label="Cabut"
        with-reason
        danger
        :run="(reason) => revokeAccess(revoking?.id ?? 0, reason)"
        @close="revoking = null"
        @done="done"
    />
</template>
