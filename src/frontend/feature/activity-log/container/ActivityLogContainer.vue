<script setup lang="ts">
import SidePanel from '@/components/ui/SidePanel.vue';
import { useListQuery } from '@/hooks/use-list-query';
import { useSidePanel } from '@/hooks/use-side-panel';
import { jam, tanggal, waktu } from '@/lib/format';
import type { ActivityLogRow } from '@/repository/activity-log/dto';
import DetailRow from '@/shared/component/DetailRow.vue';
import PageTitle from '@/shared/component/PageTitle.vue';
import RowMenu from '@/shared/component/RowMenu.vue';
import ReDateFilter from '@/shared/reusable-filter/ReDateFilter.vue';
import ReFilterSelect from '@/shared/reusable-filter/ReFilterSelect.vue';
import ReSearchBar from '@/shared/reusable-search/ReSearchBar.vue';
import ReTable from '@/shared/reusable-table/ReTable.vue';
import type { Paged } from '@/types';
import { areaOptions, logColumns } from '../data';

const props = defineProps<{ logs: Paged<ActivityLogRow>; filters: Record<string, string> }>();
const { query, goTo } = useListQuery('/admin/activity-logs', props.filters, ['logs']);
const panel = useSidePanel(() => props.logs.items);
const { current, hasNext, hasPrevious } = panel;
</script>

<template>
    <PageTitle
        title="Activity Logs"
        subtitle="Jejak semua aksi penting di panel. Catatan ini tidak bisa diubah atau dihapus."
    />
    <ReTable :columns="logColumns" :rows="logs" empty="Belum ada aktivitas yang cocok." @page="goTo">
        <template #toolbar>
            <ReSearchBar v-model="query.q" placeholder="Cari email, aksi, atau alasan..." />
            <ReFilterSelect v-model="query.area" label="Area" :options="areaOptions" />
            <ReDateFilter v-model="query.from" label="Mulai" />
            <ReDateFilter v-model="query.to" label="Akhir" />
        </template>
        <template #cell="{ row, column }">
            <template v-if="column === 'date'"
                >{{ tanggal(row.created_at) }}<span class="block text-xs">{{ jam(row.created_at) }}</span></template
            >
            <template v-else-if="column === 'actor'"
                >{{ row.actor_email ?? '-' }}<span class="block text-xs">{{ row.actor_role }}</span></template
            >
            <template v-else-if="column === 'action'">{{ row.action }}</template>
            <template v-else-if="column === 'subject'">{{ row.subject ?? '-' }}</template>
            <span v-else-if="column === 'reason'" class="line-clamp-2 max-w-60">{{ row.reason ?? '-' }}</span>
            <template v-else>{{ row.ip ?? '-' }}</template>
        </template>
        <template #actions="{ row, index }">
            <RowMenu
                :label="`Aksi log ${row.id}`"
                :actions="[{ label: 'Lihat detail', icon: 'eye', run: () => panel.open(index) }]"
            />
        </template>
    </ReTable>
    <SidePanel
        v-if="current"
        :title="current.action"
        :subtitle="waktu(current.created_at)"
        :has-next="hasNext"
        :has-previous="hasPrevious"
        @close="panel.close"
        @next="panel.move(1)"
        @previous="panel.move(-1)"
    >
        <dl class="card flex flex-col gap-3">
            <DetailRow label="Pelaku">{{ current.actor_email ?? '-' }}</DetailRow>
            <DetailRow label="Role">{{ current.actor_role ?? '-' }}</DetailRow>
            <DetailRow label="Objek">{{ current.subject ?? '-' }}</DetailRow>
            <DetailRow label="Alasan">{{ current.reason ?? '-' }}</DetailRow>
            <DetailRow label="IP">{{ current.ip ?? '-' }}</DetailRow>
            <DetailRow v-for="(value, key) in current.metadata" :key="key" :label="String(key)">{{ value }}</DetailRow>
        </dl>
    </SidePanel>
</template>
