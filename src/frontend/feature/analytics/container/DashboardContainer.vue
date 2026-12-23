<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { angka, rupiah } from '@/lib/format';
import type { DashboardData } from '@/repository/analytics/dto';
import ChartCard from '@/shared/chart/ChartCard.vue';
import LineChart from '@/shared/chart/LineChart.vue';
import StatCard from '@/shared/chart/StatCard.vue';
import PageTitle from '@/shared/component/PageTitle.vue';

defineProps<{ data: DashboardData }>();
const link = 'rounded-md bg-blue-600 px-4 py-2 text-xs font-semibold whitespace-nowrap text-white hover:bg-blue-700';
</script>

<template>
    <PageTitle title="Dashboard" subtitle="Ringkasan siswa, pendapatan, produk, dan pekerjaan yang menunggu." />
    <div class="flex flex-col gap-6">
        <div class="grid gap-5 sm:grid-cols-2 xl:grid-cols-4">
            <StatCard
                label="Total Siswa Terdaftar"
                :value="angka(data.students)"
                note="Seluruh akun siswa terdaftar."
                icon="person"
            />
            <StatCard
                label="Total Pendapatan"
                :value="rupiah(data.revenue_idr)"
                note="Setelah dikurangi refund."
                icon="wallet"
            />
            <StatCard
                label="Produk Aktif"
                :value="angka(data.active_products)"
                note="Produk yang tampil di katalog."
                icon="bag"
            />
            <StatCard
                label="Verifikasi Tertunda"
                :value="angka(data.pending_claims)"
                note="Klaim gratis yang belum diperiksa."
                icon="history"
            />
        </div>
        <ChartCard title="Tren Pendapatan" subtitle="Pendapatan terverifikasi per bulan.">
            <template #action><Link href="/admin/superadmin/business" :class="link">Lihat Detail</Link></template>
            <LineChart
                :labels="data.revenue_trend.labels"
                :series="[{ name: 'Pendapatan', color: 'var(--color-blue-600)', values: data.revenue_trend.values }]"
                :format="rupiah"
            />
        </ChartCard>
        <ChartCard title="Tren Registrasi" subtitle="Jumlah siswa baru setiap bulan.">
            <template #action><Link href="/admin/superadmin/marketing" :class="link">Lihat Detail</Link></template>
            <LineChart
                :labels="data.registration_trend.labels"
                :series="[
                    { name: 'Siswa baru', color: 'var(--color-blue-600)', values: data.registration_trend.values },
                ]"
                :format="angka"
            />
        </ChartCard>
    </div>
</template>
