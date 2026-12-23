<script setup lang="ts">
import { angka, persen, rupiah } from '@/lib/format';
import type { MarketingData } from '@/repository/analytics/dto';
import BarList from '@/shared/chart/BarList.vue';
import ChartCard from '@/shared/chart/ChartCard.vue';
import LineChart from '@/shared/chart/LineChart.vue';
import StatCard from '@/shared/chart/StatCard.vue';
import PageTitle from '@/shared/component/PageTitle.vue';
import PeriodFilter from '../component/PeriodFilter.vue';

defineProps<{ data: MarketingData; period: string }>();
</script>

<template>
    <PageTitle
        title="Marketing Analytics"
        subtitle="Pantau pertumbuhan pengguna, efektivitas kanal pemasaran, dan konversi pembelian Mekara."
    >
        <PeriodFilter path="/admin/superadmin/marketing" :period="period" :only="['data', 'period']" />
    </PageTitle>
    <div class="flex flex-col gap-6">
        <div class="grid gap-6 md:grid-cols-2">
            <StatCard
                label="Total Siswa Terdaftar"
                :value="angka(data.students)"
                note="Akun siswa yang mendaftar pada periode ini."
                icon="person"
            />
            <StatCard
                label="Konversi Pembelian"
                :value="persen(data.paid_conversion)"
                note="Persentase siswa yang telah melakukan pembelian."
                icon="wallet"
            />
        </div>
        <ChartCard title="Tren Registrasi" subtitle="Pertumbuhan jumlah siswa baru setiap bulan.">
            <LineChart
                :labels="data.trend.labels"
                :series="[
                    { name: 'Mendaftar', color: 'var(--color-blue-600)', values: data.trend.registered },
                    { name: 'Sudah membayar', color: 'var(--color-orange-500)', values: data.trend.paying },
                ]"
                :format="angka"
            />
        </ChartCard>
        <div class="grid gap-5 xl:grid-cols-2">
            <ChartCard
                title="Sumber Akuisisi Pengguna"
                subtitle="Distribusi siswa berdasarkan sumber informasi mengenai Mekara."
                ><BarList :items="data.acquisition" :format="angka"
            /></ChartCard>
            <ChartCard
                title="Pendapatan per Kanal"
                subtitle="Kontribusi pendapatan berdasarkan sumber akuisisi pengguna."
                ><BarList :items="data.revenue_by_source" :format="rupiah"
            /></ChartCard>
        </div>
        <ChartCard title="Konversi per Kanal" subtitle="N/A berarti belum ada siswa terdaftar dari kanal itu.">
            <div class="overflow-x-auto">
                <table class="w-full min-w-[520px] text-left">
                    <thead class="border-y border-gray-100 bg-gray-50 text-xs">
                        <tr>
                            <th class="px-4 py-3">Kanal</th>
                            <th class="px-4 py-3">Terdaftar</th>
                            <th class="px-4 py-3">Konversi berbayar</th>
                            <th class="px-4 py-3">Konversi klaim gratis</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr
                            v-for="row in data.sources"
                            :key="row.source"
                            class="border-b border-gray-100 font-medium text-gray-600"
                        >
                            <td class="px-4 py-3">{{ row.source }}</td>
                            <td class="px-4 py-3">{{ angka(row.registered) }}</td>
                            <td class="px-4 py-3">{{ persen(row.paid_conversion) }}</td>
                            <td class="px-4 py-3">{{ persen(row.claim_conversion) }}</td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </ChartCard>
    </div>
</template>
