<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';
import FormField from '@/components/ui/FormField.vue';
import IconButton from '@/components/ui/IconButton.vue';
import { useListQuery } from '@/hooks/use-list-query';
import { inviteAdmin, revokeInvitation, setAdminStatus } from '@/repository/admin/action';
import type { AdminRow } from '@/repository/admin/dto';
import PageTitle from '@/shared/component/PageTitle.vue';
import RowMenu from '@/shared/component/RowMenu.vue';
import StatusPill from '@/shared/component/StatusPill.vue';
import ConfirmDialog from '@/shared/reusable-confirm/ConfirmDialog.vue';
import ReFilterSelect from '@/shared/reusable-filter/ReFilterSelect.vue';
import ReSearchBar from '@/shared/reusable-search/ReSearchBar.vue';
import ReTable from '@/shared/reusable-table/ReTable.vue';
import type { ApiResult, Paged, RowAction } from '@/types';
import { adminColumns, roleLabel, statusLabel, statusOptions, statusTone } from '../data';

const props = defineProps<{ admins: Paged<AdminRow>; filters: Record<string, string> }>();
const { query, goTo } = useListQuery('/admin/superadmin/admins', props.filters, ['admins']);

const inviting = ref(false);
const email = ref('');
const phone = ref('');
const changing = ref<AdminRow | null>(null);

function changeLabel(row: AdminRow): string {
    if (row.status === 'invited') {
        return 'Batalkan undangan';
    }
    return row.status === 'active' ? 'Nonaktifkan' : 'Aktifkan';
}

function actions(row: AdminRow): RowAction[] {
    const activating = row.status === 'inactive' || row.status === 'suspended';
    return [
        {
            label: changeLabel(row),
            icon: activating ? 'check' : 'close',
            danger: !activating,
            run: () => (changing.value = row),
        },
    ];
}

function change(reason: string): Promise<ApiResult> {
    const row = changing.value;
    if (!row) {
        return Promise.resolve({ ok: false, problems: [] });
    }
    return row.status === 'invited'
        ? revokeInvitation(row.id, reason)
        : setAdminStatus(row.id, row.status === 'active' ? 'inactive' : 'active', reason);
}

function done() {
    inviting.value = false;
    changing.value = null;
    email.value = '';
    phone.value = '';
    router.reload({ only: ['admins'] });
}
</script>

<template>
    <PageTitle title="Admin Management" subtitle="Kelola akun tim internal dan undangan Admin.">
        <IconButton icon="add" label="Undang admin" tone="blue" size="lg" @click="inviting = true" />
    </PageTitle>
    <ReTable :columns="adminColumns" :rows="admins" empty="Belum ada admin yang cocok." @page="goTo">
        <template #toolbar>
            <ReSearchBar v-model="query.q" placeholder="Cari Data" />
            <ReFilterSelect v-model="query.status" label="Status" :options="statusOptions" />
        </template>
        <template #cell="{ row, column }">
            <template v-if="column === 'code'">{{ row.code }}</template>
            <template v-else-if="column === 'name'">{{ row.name }}</template>
            <template v-else-if="column === 'email'">{{ row.email }}</template>
            <template v-else-if="column === 'phone'">{{ row.phone ?? '-' }}</template>
            <template v-else-if="column === 'role'">{{ roleLabel[row.role] }}</template>
            <StatusPill v-else :tone="statusTone[row.status]">{{ statusLabel[row.status] }}</StatusPill>
        </template>
        <template #actions="{ row }"
            ><RowMenu v-if="!row.is_self" :label="`Aksi ${row.email}`" :actions="actions(row)"
        /></template>
    </ReTable>
    <ConfirmDialog
        v-if="inviting"
        title="Undang Admin"
        message="Pastikan 2-Step Verification sudah aktif di akun Google ini sebelum mengundang. Admin masuk lewat login Google biasa."
        confirm-label="Undang"
        with-reason
        :run="(reason) => inviteAdmin(email, phone, reason)"
        @close="inviting = false"
        @done="done"
    >
        <FormField label="Email Google"
            ><input v-model="email" type="email" required maxlength="255" class="field"
        /></FormField>
        <FormField label="Kontak"
            ><input v-model="phone" type="tel" maxlength="20" class="field" placeholder="08..."
        /></FormField>
    </ConfirmDialog>
    <ConfirmDialog
        v-if="changing"
        :title="changeLabel(changing)"
        :message="
            changing.status === 'active'
                ? `Semua sesi ${changing.email} langsung diputus.`
                : `Aksi ini berlaku untuk ${changing.email}.`
        "
        :confirm-label="changeLabel(changing)"
        :danger="changing.status === 'active' || changing.status === 'invited'"
        with-reason
        :run="change"
        @close="changing = null"
        @done="done"
    />
</template>
