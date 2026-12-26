<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import google from '@/assets/landing/google.svg';
import NeoButton from '@/components/ui/NeoButton.vue';
import BrandPopup from '@/shared/component/BrandPopup.vue';

const emit = defineEmits<{ close: [] }>();
const page = usePage();
// Di `/login`, halaman tujuan sudah diingat server sebelum pengunjung diarahkan ke sini.
const href = computed(() => {
    const path = page.url.split(/[?#]/)[0];
    return ['/', '/login'].includes(path)
        ? '/auth/google/redirect'
        : `/auth/google/redirect?kembali=${encodeURIComponent(path)}`;
});
</script>

<template>
    <BrandPopup
        title="Mulai Langkahmu!"
        text="Selangkah lebih dekat dengan PTN impianmu. Masuk atau daftar untuk mulai belajar bersama Mekara."
        @close="emit('close')"
    >
        <NeoButton :href="href" external variant="white" class="w-full font-normal!"
            ><img :src="google" alt="" width="24" height="24" class="size-5" />Lanjutkan dengan Google</NeoButton
        >
        <p class="text-xs font-medium">
            Dengan melanjutkan, kamu menyetujui
            <a href="/info/syarat" class="text-blue-600 hover:underline">Syarat &amp; Ketentuan</a> serta
            <a href="/info/privasi" class="text-blue-600 hover:underline">Kebijakan Privasi</a> Mekara SNBT.
        </p>
    </BrandPopup>
</template>
