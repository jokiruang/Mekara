<script setup lang="ts">
import mascot from '@/assets/landing/mascot-reading.svg';
import NeoButton from '@/components/ui/NeoButton.vue';
import AnimatedMascot from '@/shared/component/AnimatedMascot.vue';
import CenteredMessage from '@/shared/component/CenteredMessage.vue';
</script>

<template>
    <CenteredMessage
        lead="Masuk ke"
        highlight="Mekara SNBT"
        text="Pakai akun Google kamu. Akun baru dibuat otomatis saat pertama kali masuk."
    >
        <AnimatedMascot :src="mascot" :width="477" :height="318" class="w-full max-w-sm" />
        <NeoButton href="/auth/google/redirect" external icon="login" class="w-full max-w-xs"
            >Masuk dengan Google</NeoButton
        >
        <p class="max-w-sm text-gray-600">
            Dengan masuk, kamu menyetujui
            <a href="/info/syarat" class="text-blue-600 underline">Syarat &amp; Ketentuan</a> dan
            <a href="/info/privasi" class="text-blue-600 underline">Kebijakan Privasi</a>.
        </p>
    </CenteredMessage>
</template>
