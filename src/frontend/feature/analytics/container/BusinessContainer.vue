<script setup lang="ts">
import { angka, rupiah } from '@/lib/format';
import type { BusinessData } from '@/repository/analytics/dto';
import BarList from '@/shared/chart/BarList.vue';
import ChartCard from '@/shared/chart/ChartCard.vue';
import LineChart from '@/shared/chart/LineChart.vue';
import PageTitle from '@/shared/component/PageTitle.vue';
import PeriodFilter from '../component/PeriodFilter.vue';

defineProps<{ data: BusinessData; period: string }>();
</script>

<template>
    <PageTitle
        title="Business Analytics"
        subtitle="Pantau pendapatan, performa penjualan, dan kontribusi setiap produk terhadap pertumbuhan bisnis Mekara."
    >
        <PeriodFilter path="/admin/superadmin/business" :period="period" :only="['data', 'period']" />
    </PageTitle>
    <div class="flex flex-col gap-6">
        <dl class="grid gap-4 sm:grid-cols-2 xl:grid-cols-5">
            <div
                v-for="[label, value] in [
                    ['Gross revenue', rupiah(data.gross_idr)],
                    ['Refund', rupiah(data.refund_idr)],
                    ['Biaya gateway', rupiah(data.fee_idr)],
                    ['Dana bersih', rupiah(data.net_idr)],
                    ['Siswa membayar', angka(data.paying_users)],
                ]"
                :key="label"
                class="rounded-lg border border-gray-100 p-4"
            >
                <dt class="font-medium text-gray-600">{{ label }}</dt>
                <dd class="mt-1 text-xl font-semibold">{{ value }}</dd>
            </div>
        </dl>
        <ChartCard
            title="Tren Pendapatan"
            subtitle="Perkembangan pendapatan Mekara dari bulan ke bulan, sebelum refund."
        >
            <LineChart
                :labels="data.trend.labels"
                :series="[{ name: 'Pendapatan', color: 'var(--color-blue-600)', values: data.trend.values }]"
                :format="rupiah"
            />
        </ChartCard>
        <div class="grid gap-5 xl:grid-cols-2">
            <ChartCard title="Pendapatan per Produk" subtitle="Kontribusi pendapatan dari setiap produk Mekara."
                ><BarList :items="data.revenue_by_product" :format="rupiah"
            /></ChartCard>
            <ChartCard title="Penjualan per Produk" subtitle="Perbandingan jumlah penjualan setiap produk Mekara."
                ><BarList :items="data.sales_by_product" :format="angka"
            /></ChartCard>
        </div>
        <ChartCard
            title="Penjualan berdasarkan Jenis Produk"
            subtitle="Distribusi penjualan antara produk satuan dan paket."
            ><BarList :items="data.sales_by_kind" :format="angka"
        /></ChartCard>
    </div>
</template>
