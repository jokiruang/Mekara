<script setup lang="ts">
import { useListQuery } from '@/hooks/use-list-query';
import ReFilterSelect from '@/shared/reusable-filter/ReFilterSelect.vue';

const props = defineProps<{ path: string; period: string; only: string[] }>();
const { query } = useListQuery(props.path, { period: props.period }, props.only);
const options = [
    { value: '30d', label: '30 hari terakhir' },
    { value: '90d', label: '90 hari terakhir' },
    { value: '12m', label: '12 bulan terakhir' },
];
</script>

<template><ReFilterSelect v-model="query.period" label="Semua waktu" :options="options" /></template>
