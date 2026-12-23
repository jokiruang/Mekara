<script setup lang="ts">
import ReportContainer from '@/feature/report/container/ReportContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { ReportRow } from '@/repository/report/dto';
import type { Paged } from '@/types';

defineProps<{ reports: Paged<ReportRow>; filters: Record<string, string> }>();
</script>

<template>
    <MainLayout section="Product & Sales" title="Laporan Soal"
        ><ReportContainer :reports="reports" :filters="filters"
    /></MainLayout>
</template>
