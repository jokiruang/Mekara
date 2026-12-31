<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { computed, reactive, ref } from 'vue';
import FileField from '@/components/ui/FileField.vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { submitClaim } from '@/repository/store/action';
import type { StudentClaim } from '@/repository/store/dto';
import CenteredMessage from '@/shared/component/CenteredMessage.vue';
import ProblemList from '@/shared/component/ProblemList.vue';
import { proofs, requirements } from '../data';

const props = defineProps<{ product: { id: number; name: string }; claim: StudentClaim | null }>();
const files = reactive<Record<string, File>>({});
const busy = ref(false);
const problems = ref<string[]>([]);
const complete = computed(() => proofs.every((proof) => files[proof.kind]));

function pick(kind: string, file: File) {
    if (file.size > 2 * 1024 * 1024) {
        problems.value = ['Ukuran tiap gambar maksimal 2 MB.'];
        return;
    }
    problems.value = [];
    files[kind] = file;
}

async function submit() {
    busy.value = true;
    const result = await submitClaim(props.product.id, files);
    busy.value = false;
    problems.value = result.problems;
    if (result.ok) {
        router.reload();
    }
}
</script>

<template>
    <CenteredMessage
        v-if="claim?.status === 'pending_review'"
        lead="Klaim terkirim,"
        highlight="sedang divalidasi"
        text="Klaim kamu akan divalidasi oleh Admin dalam waktu 24 jam. Jika setelah 24 jam belum ada konfirmasi, silakan hubungi Service Center melalui WhatsApp."
    >
        <p class="font-medium">{{ claim.product_name }} ({{ claim.code }})</p>
        <NeoButton href="/my-tryouts">Buka Paket Saya</NeoButton>
    </CenteredMessage>
    <CenteredMessage
        v-else-if="claim?.status === 'approved'"
        lead="Klaim gratismu"
        highlight="sudah dipakai"
        text="Satu akun mendapat satu klaim gratis. Lanjutkan latihanmu atau pilih paket lain."
    >
        <NeoButton href="/my-tryouts" icon="play">Buka Paket Saya</NeoButton>
    </CenteredMessage>
    <div v-else class="page flex max-w-[740px]! flex-col gap-6 py-10">
        <h1 class="text-2xl leading-tight font-semibold">Klaim {{ product.name }}</h1>
        <div v-if="claim?.status === 'rejected'" class="rounded-lg bg-red-50 p-4 text-red-600">
            <p class="font-semibold">Klaim sebelumnya ditolak</p>
            <p>{{ claim.reject_reason }}</p>
            <p class="mt-1">Perbaiki buktinya, lalu kirim lagi.</p>
        </div>
        <section class="flex flex-col gap-4 text-base text-gray-600">
            <h2 class="text-lg font-semibold text-gray-800">Syarat Klaim Free Tryout Mekara</h2>
            <p>Penuhi persyaratan berikut dan unggah bukti berupa screenshot:</p>
            <ol class="flex list-decimal flex-col gap-3 pl-5">
                <li v-for="requirement in requirements" :key="requirement.text">
                    {{ requirement.text }} - <span class="font-medium">{{ requirement.count }} screenshot</span>.
                    <a
                        v-if="requirement.link"
                        :href="requirement.link.href"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="font-semibold text-blue-600 hover:underline"
                        >{{ requirement.link.label }}</a
                    >
                </li>
            </ol>
            <p class="font-semibold text-gray-800">Total: {{ proofs.length }} screenshot.</p>
            <p>
                Pastikan seluruh bukti valid, jelas, dan dapat terbaca. Informasi pribadi anggota grup lain boleh
                disamarkan. Pengajuan klaim akan diverifikasi oleh admin maksimal 1 × 24 jam setelah dikirim.
            </p>
            <p>Ada kendala? Jangan ragu untuk menghubungi MinKara melalui Mekara Community! 💙</p>
        </section>
        <form class="neo-card flex flex-col gap-5 p-6" @submit.prevent="submit">
            <FileField
                v-for="proof in proofs"
                :key="proof.kind"
                :label="proof.label"
                accept="image/png,image/jpeg,image/webp"
                @pick="pick(proof.kind, $event)"
            />
            <p class="text-gray-600">
                Format PNG, JPG, atau WebP, maksimal 2 MB per gambar. Bukti hanya dilihat Admin dan dihapus otomatis
                setelah 90 hari.
            </p>
            <ProblemList :problems="problems" />
            <NeoButton type="submit" class="self-end" :disabled="!complete" :busy="busy">{{
                busy ? 'Mengirim...' : 'Kirim Klaim'
            }}</NeoButton>
        </form>
    </div>
</template>
