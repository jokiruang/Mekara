<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref, watch } from 'vue';
import IconButton from '@/components/ui/IconButton.vue';
import SidePanel from '@/components/ui/SidePanel.vue';
import { useListQuery } from '@/hooks/use-list-query';
import { useSidePanel } from '@/hooks/use-side-panel';
import { rupiah, waktu } from '@/lib/format';
import { revokeAccess } from '@/repository/access/action';
import { deleteUser, fetchUser, setUserStatus } from '@/repository/user/action';
import type { UserAccess, UserDetail, UserRow } from '@/repository/user/dto';
import DetailRow from '@/shared/component/DetailRow.vue';
import PageTitle from '@/shared/component/PageTitle.vue';
import RowMenu from '@/shared/component/RowMenu.vue';
import StatusPill from '@/shared/component/StatusPill.vue';
import ExportButton from '@/shared/export/ExportButton.vue';
import ConfirmDialog from '@/shared/reusable-confirm/ConfirmDialog.vue';
import ReFilterSelect from '@/shared/reusable-filter/ReFilterSelect.vue';
import ReSearchBar from '@/shared/reusable-search/ReSearchBar.vue';
import ReTable from '@/shared/reusable-table/ReTable.vue';
import type { Paged } from '@/types';
import { sourceLabel, sourceOptions, statusLabel, statusOptions, statusTone, userColumns } from '../data';

const props = defineProps<{ users: Paged<UserRow>; filters: Record<string, string> }>();
const { query, goTo } = useListQuery('/admin/superadmin/users', props.filters, ['users']);
const panel = useSidePanel(() => props.users.items);
const { current, hasNext, hasPrevious } = panel;

const detail = ref<UserDetail | null>(null);
const revoking = ref<UserAccess | null>(null);
const changing = ref<UserRow | null>(null);
const deleting = ref<UserRow | null>(null);

async function load(id: number | undefined) {
    detail.value = null;
    const data = id ? await fetchUser(id) : null;
    if (current.value?.id === id) {
        detail.value = data;
    }
}
watch(() => current.value?.id, load);

function done() {
    revoking.value = null;
    changing.value = null;
    router.reload({ only: ['users'] });
    void load(current.value?.id);
}

function deleted() {
    deleting.value = null;
    panel.close();
    router.reload({ only: ['users'] });
}
</script>

<template>
    <PageTitle title="User Management" subtitle="Direktori siswa, aktivitas akademik, transaksi, dan status hak akses.">
        <ExportButton kind="users" :filters="query" />
    </PageTitle>
    <ReTable :columns="userColumns" :rows="users" empty="Belum ada siswa yang cocok." @page="goTo">
        <template #toolbar>
            <ReSearchBar v-model="query.q" placeholder="Cari Data" />
            <ReFilterSelect v-model="query.source" label="Sumber" :options="sourceOptions" />
            <ReFilterSelect v-model="query.status" label="Status" :options="statusOptions" />
        </template>
        <template #cell="{ row, column }">
            <template v-if="column === 'code'">{{ row.code }}</template>
            <template v-else-if="column === 'name'">{{ row.name }}</template>
            <template v-else-if="column === 'email'">{{ row.email }}</template>
            <template v-else-if="column === 'school'">{{ row.school ?? '-' }}</template>
            <template v-else-if="column === 'domicile'">{{ row.domicile ?? '-' }}</template>
            <template v-else-if="column === 'source'">{{
                row.source ? (sourceLabel[row.source] ?? row.source) : '-'
            }}</template>
            <StatusPill v-else :tone="statusTone[row.status]">{{ statusLabel[row.status] }}</StatusPill>
        </template>
        <template #actions="{ row, index }">
            <RowMenu
                :label="`Aksi ${row.name}`"
                :actions="[
                    { label: 'Lihat detail', icon: 'eye', run: () => panel.open(index) },
                    row.status === 'active'
                        ? { label: 'Suspend', icon: 'lock', danger: true, run: () => (changing = row) }
                        : { label: 'Aktifkan', icon: 'check', run: () => (changing = row) },
                    { label: 'Hapus akun', icon: 'delete', danger: true, run: () => (deleting = row) },
                ]"
            />
        </template>
    </ReTable>
    <SidePanel
        v-if="current"
        :title="current.name"
        :subtitle="current.code"
        :has-next="hasNext"
        :has-previous="hasPrevious"
        @close="panel.close"
        @next="panel.move(1)"
        @previous="panel.move(-1)"
    >
        <section class="card flex flex-col gap-3">
            <h3 class="card-title">Profile</h3>
            <dl class="flex flex-col gap-3">
                <DetailRow label="Email">{{ current.email }}</DetailRow>
                <DetailRow label="Sekolah">{{ current.school ?? '-' }}</DetailRow>
                <DetailRow label="Domisili">{{ current.domicile ?? '-' }}</DetailRow>
                <DetailRow label="Sumber">{{
                    current.source ? (sourceLabel[current.source] ?? current.source) : '-'
                }}</DetailRow>
                <DetailRow label="Registrasi">{{ waktu(detail?.registered_at ?? null) }}</DetailRow>
                <DetailRow label="Terakhir masuk">{{ waktu(detail?.last_login_at ?? null) }}</DetailRow>
                <DetailRow label="Total pembayaran">{{ rupiah(detail?.paid_total_idr ?? 0) }}</DetailRow>
            </dl>
        </section>
        <section class="card flex flex-col gap-3">
            <h3 class="card-title">Hak akses produk</h3>
            <div
                v-for="access in detail?.accesses"
                :key="access.entitlement_id"
                class="flex items-center justify-between gap-4"
            >
                <div>
                    <p class="font-medium">{{ access.content_title }}</p>
                    <p class="text-xs text-gray-600">
                        {{
                            access.source === 'purchase'
                                ? 'Pembelian'
                                : access.source === 'claim'
                                  ? 'Klaim gratis'
                                  : 'Manual'
                        }}: {{ access.attempts_left }} kesempatan
                    </p>
                </div>
                <IconButton
                    icon="close"
                    tone="red"
                    :label="`Cabut akses ${access.content_title}`"
                    @click="revoking = access"
                />
            </div>
            <p v-if="!detail" class="text-gray-400">Memuat...</p>
            <p v-else-if="detail.accesses.length === 0" class="text-gray-400">Belum punya akses.</p>
        </section>
        <ConfirmDialog
            v-if="revoking"
            title="Cabut akses"
            :message="`Akses ke ${revoking.content_title} dicabut dari ${current.name}. Uang tidak dikembalikan lewat aksi ini.`"
            confirm-label="Cabut"
            with-reason
            danger
            :run="(reason) => revokeAccess(revoking?.entitlement_id ?? 0, reason)"
            @close="revoking = null"
            @done="done"
        />
    </SidePanel>
    <ConfirmDialog
        v-if="changing"
        :title="changing.status === 'active' ? 'Suspend siswa' : 'Aktifkan siswa'"
        :message="
            changing.status === 'active'
                ? `${changing.name} langsung keluar dan tidak bisa login lagi.`
                : `${changing.name} bisa login lagi.`
        "
        :confirm-label="changing.status === 'active' ? 'Suspend' : 'Aktifkan'"
        :danger="changing.status === 'active'"
        with-reason
        :run="
            (reason) => setUserStatus(changing?.id ?? 0, changing?.status === 'active' ? 'suspended' : 'active', reason)
        "
        @close="changing = null"
        @done="done"
    />
    <ConfirmDialog
        v-if="deleting"
        title="Hapus akun siswa"
        :message="`Akun ${deleting.name} (${deleting.email}) dihapus permanen dan tidak bisa dikembalikan. Hanya bisa untuk akun yang belum punya pesanan, akses, klaim, atau ujian.`"
        confirm-label="Hapus"
        danger
        with-reason
        :run="(reason) => deleteUser(deleting?.id ?? 0, reason)"
        @close="deleting = null"
        @done="deleted"
    />
</template>
