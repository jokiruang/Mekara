<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';
import BaseButton from '@/components/ui/BaseButton.vue';
import { setComingSoon, setMaintenance } from '@/repository/setting/action';
import PageTitle from '@/shared/component/PageTitle.vue';
import StatusPill from '@/shared/component/StatusPill.vue';
import ConfirmDialog from '@/shared/reusable-confirm/ConfirmDialog.vue';

defineProps<{ maintenance: boolean; comingSoon: boolean }>();
const asking = ref<'maintenance' | 'coming-soon' | null>(null);

function done() {
    asking.value = null;
    router.reload({ only: ['maintenance', 'coming_soon'] });
}
</script>

<template>
    <PageTitle title="Settings" subtitle="Atur kapan halaman siswa dibuka atau ditutup." />
    <section class="card flex max-w-3xl flex-col gap-5">
        <div class="flex items-center justify-between">
            <h2 class="card-title">Maintenance Mode</h2>
            <StatusPill :tone="maintenance ? 'yellow' : 'blue'">{{ maintenance ? 'Menyala' : 'Mati' }}</StatusPill>
        </div>
        <p class="text-gray-600">
            Saat menyala, halaman siswa diganti halaman pemeliharaan. Teksnya sudah tetap. Siswa tidak bisa memulai
            ujian baru, checkout, atau mengirim klaim. Panel ini, ujian yang sedang berjalan, dan notifikasi pembayaran
            Midtrans tetap jalan.
        </p>
        <BaseButton class="self-end" :variant="maintenance ? 'primary' : 'danger'" @click="asking = 'maintenance'">
            {{ maintenance ? 'Matikan maintenance' : 'Nyalakan maintenance' }}
        </BaseButton>
    </section>
    <section class="card mt-5 flex max-w-3xl flex-col gap-5">
        <div class="flex items-center justify-between">
            <h2 class="card-title">Coming Soon</h2>
            <StatusPill :tone="comingSoon ? 'yellow' : 'blue'">{{ comingSoon ? 'Menyala' : 'Mati' }}</StatusPill>
        </div>
        <p class="text-gray-600">
            Saat menyala, halaman siswa diganti halaman Proses Pengembangan. Teksnya sudah tetap. Halaman Tentang Mekara
            dan panel ini tetap terbuka, tanpa menu situs. Kalau Maintenance Mode juga menyala, yang tampil halaman
            maintenance.
        </p>
        <div class="flex flex-wrap items-center justify-end gap-4">
            <a href="/coming-soon" target="_blank" class="font-semibold text-blue-600 hover:underline">Lihat halaman</a>
            <BaseButton :variant="comingSoon ? 'primary' : 'danger'" @click="asking = 'coming-soon'">
                {{ comingSoon ? 'Matikan coming soon' : 'Nyalakan coming soon' }}
            </BaseButton>
        </div>
    </section>
    <ConfirmDialog
        v-if="asking === 'maintenance'"
        :title="maintenance ? 'Matikan maintenance' : 'Nyalakan maintenance'"
        :message="
            maintenance ? 'Halaman siswa kembali bisa dipakai.' : 'Halaman siswa langsung diganti halaman pemeliharaan.'
        "
        :danger="!maintenance"
        with-reason
        :run="(reason) => setMaintenance(!maintenance, reason)"
        @close="asking = null"
        @done="done"
    />
    <ConfirmDialog
        v-if="asking === 'coming-soon'"
        :title="comingSoon ? 'Matikan coming soon' : 'Nyalakan coming soon'"
        :message="
            comingSoon
                ? 'Halaman siswa kembali bisa dipakai.'
                : 'Halaman siswa langsung diganti halaman Proses Pengembangan.'
        "
        :danger="!comingSoon"
        with-reason
        :run="(reason) => setComingSoon(!comingSoon, reason)"
        @close="asking = null"
        @done="done"
    />
</template>
