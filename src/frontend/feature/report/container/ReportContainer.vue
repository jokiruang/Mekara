<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref, watch } from 'vue';
import BaseButton from '@/components/ui/BaseButton.vue';
import BaseSelect from '@/components/ui/BaseSelect.vue';
import FormField from '@/components/ui/FormField.vue';
import SidePanel from '@/components/ui/SidePanel.vue';
import { useListQuery } from '@/hooks/use-list-query';
import { useSidePanel } from '@/hooks/use-side-panel';
import { tanggal } from '@/lib/format';
import { correctKey, excludeQuestion, updateReport } from '@/repository/report/action';
import type { ReportRow, ReportStatus } from '@/repository/report/dto';
import DetailRow from '@/shared/component/DetailRow.vue';
import PageTitle from '@/shared/component/PageTitle.vue';
import ProblemList from '@/shared/component/ProblemList.vue';
import RowMenu from '@/shared/component/RowMenu.vue';
import StatusPill from '@/shared/component/StatusPill.vue';
import ConfirmDialog from '@/shared/reusable-confirm/ConfirmDialog.vue';
import ReFilterSelect from '@/shared/reusable-filter/ReFilterSelect.vue';
import ReSearchBar from '@/shared/reusable-search/ReSearchBar.vue';
import ReTable from '@/shared/reusable-table/ReTable.vue';
import type { ApiResult, Paged } from '@/types';
import { kindLabel, kindOptions, reportColumns, statusLabel, statusOptions, statusTone } from '../data';

const props = defineProps<{ reports: Paged<ReportRow>; filters: Record<string, string> }>();
const { query, goTo } = useListQuery('/admin/reports', props.filters, ['reports']);
const panel = useSidePanel(() => props.reports.items);
const { current, hasNext, hasPrevious } = panel;

const status = ref('');
const note = ref('');
const key = ref('');
const busy = ref(false);
const correcting = ref(false);
const excluding = ref(false);
const problems = ref<string[]>([]);

watch(
    () => current.value?.id,
    () => {
        status.value = current.value?.status ?? '';
        note.value = current.value?.resolution_note ?? '';
        key.value = current.value?.current_key ?? '';
        problems.value = [];
    },
);

function done(result: ApiResult) {
    correcting.value = false;
    excluding.value = false;
    problems.value = result.problems;
    router.reload({ only: ['reports'] });
}

async function save(id: number) {
    busy.value = true;
    done(await updateReport(id, status.value as ReportStatus, note.value));
    busy.value = false;
}
</script>

<template>
    <PageTitle title="Laporan Soal" subtitle="Tindak lanjuti laporan siswa. Menutup laporan tidak mengubah nilai." />
    <ReTable :columns="reportColumns" :rows="reports" empty="Belum ada laporan yang cocok." @page="goTo">
        <template #toolbar>
            <ReSearchBar v-model="query.q" placeholder="Cari tryout atau isi laporan..." />
            <ReFilterSelect v-model="query.kind" label="Jenis" :options="kindOptions" />
            <ReFilterSelect v-model="query.status" label="Status" :options="statusOptions" />
        </template>
        <template #cell="{ row, column }">
            <template v-if="column === 'content'"
                >{{ row.content_title }}<span class="block text-xs">{{ row.location }}</span></template
            >
            <template v-else-if="column === 'kind'">{{ kindLabel[row.kind] ?? row.kind }}</template>
            <span v-else-if="column === 'note'" class="line-clamp-2 max-w-72">{{ row.note || '-' }}</span>
            <template v-else-if="column === 'date'">{{ tanggal(row.created_at) }}</template>
            <StatusPill v-else :tone="statusTone[row.status]">{{ statusLabel[row.status] }}</StatusPill>
        </template>
        <template #actions="{ row, index }">
            <RowMenu
                :label="`Aksi laporan ${row.id}`"
                :actions="[{ label: 'Tangani', icon: 'eye', run: () => panel.open(index) }]"
            />
        </template>
    </ReTable>
    <SidePanel
        v-if="current"
        :title="current.content_title"
        :subtitle="current.location"
        :has-next="hasNext"
        :has-previous="hasPrevious"
        @close="panel.close"
        @next="panel.move(1)"
        @previous="panel.move(-1)"
    >
        <section class="card flex flex-col gap-3">
            <h3 class="card-title">Laporan</h3>
            <dl class="flex flex-col gap-3">
                <DetailRow label="Pelapor">{{ current.user_name }}</DetailRow>
                <DetailRow label="Jenis">{{ kindLabel[current.kind] ?? current.kind }}</DetailRow>
                <DetailRow label="Catatan">{{ current.note || '-' }}</DetailRow>
                <DetailRow label="Pertanyaan"
                    ><span class="whitespace-pre-line">{{ current.question_body }}</span></DetailRow
                >
                <DetailRow label="Kunci saat ini">{{ current.current_key }}</DetailRow>
            </dl>
        </section>
        <form class="card flex flex-col gap-4" @submit.prevent="save(current.id)">
            <h3 class="card-title">Penanganan</h3>
            <FormField label="Status"><BaseSelect v-model="status" :options="statusOptions" /></FormField>
            <FormField label="Catatan penanganan">
                <textarea v-model="note" rows="3" maxlength="1000" class="field" />
            </FormField>
            <ProblemList :problems="problems" />
            <BaseButton type="submit" class="self-end" :busy="busy">Simpan</BaseButton>
        </form>
        <section class="card flex flex-col gap-4">
            <h3 class="card-title">Koreksi kunci</h3>
            <p class="text-gray-600">
                Mengubah kunci menghitung ulang nilai semua siswa yang mengerjakan soal ini. Tulis huruf untuk pilihan
                (A atau A,C), B,S,B untuk benar/salah, atau angka untuk isian.
            </p>
            <FormField label="Kunci baru"><input v-model="key" maxlength="100" class="field" /></FormField>
            <BaseButton variant="outline" class="self-end" :disabled="!key.trim()" @click="correcting = true"
                >Koreksi dan hitung ulang</BaseButton
            >
        </section>
        <section class="card flex flex-col gap-4">
            <h3 class="card-title">Batalkan soal</h3>
            <p class="text-gray-600">
                Soal yang dibatalkan tidak dihitung benar, salah, maupun kosong. Pakai kalau soalnya cacat dan tidak
                bisa diperbaiki.
            </p>
            <p v-if="current.excluded" class="font-medium">Soal ini sudah dibatalkan.</p>
            <BaseButton v-else variant="danger" class="self-end" @click="excluding = true">Batalkan Soal</BaseButton>
        </section>
        <ConfirmDialog
            v-if="excluding"
            title="Batalkan soal"
            message="Soal dikeluarkan dari penilaian dan nilai semua siswa yang mengerjakannya dihitung ulang. Aksi ini tidak bisa dibalik."
            confirm-label="Batalkan Soal"
            with-reason
            danger
            :run="(reason) => excludeQuestion(current?.question_id ?? 0, reason)"
            @close="excluding = false"
            @done="done"
        />
        <ConfirmDialog
            v-if="correcting"
            title="Koreksi kunci jawaban"
            :message="`Kunci diubah menjadi ${key} dan nilai yang terdampak dihitung ulang.`"
            confirm-label="Koreksi"
            with-reason
            danger
            :run="(reason) => correctKey(current?.question_id ?? 0, key, reason)"
            @close="correcting = false"
            @done="done"
        />
    </SidePanel>
</template>
