<script setup lang="ts">
import { ref } from 'vue';
import excel from '@/assets/icons/excel.svg';
import { requestExport } from '@/repository/transaction/action';
import ConfirmDialog from '@/shared/reusable-confirm/ConfirmDialog.vue';
import type { ApiResult } from '@/types';

const props = defineProps<{ kind: 'transactions' | 'users'; filters: Record<string, string> }>();
const asking = ref(false);
const format = ref<'xlsx' | 'csv'>('xlsx');

const run = (reason: string) => requestExport(props.kind, format.value, reason, props.filters);

function done(result: ApiResult) {
    asking.value = false;
    const url = (result.data as { url?: string } | undefined)?.url;
    if (url) {
        window.location.assign(url);
    }
}
</script>

<template>
    <button
        type="button"
        class="flex items-center gap-2 rounded-md border border-green-500 px-6 py-3 font-semibold text-green-500 hover:bg-gray-50"
        @click="asking = true"
    >
        Export Excel
        <img :src="excel" alt="" width="24" height="24" />
    </button>
    <ConfirmDialog
        v-if="asking"
        title="Export data"
        message="Data diexport sesuai filter yang sedang aktif. Aksi ini dicatat di Activity Logs."
        confirm-label="Export"
        with-reason
        :run="run"
        @close="asking = false"
        @done="done"
    >
        <fieldset class="flex gap-6">
            <legend class="mb-2 font-medium">Format</legend>
            <label v-for="item in ['xlsx', 'csv'] as const" :key="item" class="flex items-center gap-2">
                <input v-model="format" type="radio" name="format" :value="item" class="accent-blue-600" />{{
                    item.toUpperCase()
                }}
            </label>
        </fieldset>
    </ConfirmDialog>
</template>
