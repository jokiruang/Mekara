<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import mascot from '@/assets/landing/mascot-reading.svg';
import NeoButton from '@/components/ui/NeoButton.vue';
import AnimatedMascot from '@/shared/component/AnimatedMascot.vue';
import CenteredMessage from '@/shared/component/CenteredMessage.vue';

const page = usePage();
</script>

<template>
    <CenteredMessage
        lead="Selamat datang di Mekara,"
        :highlight="`${page.props.auth.user?.name}!`"
        text="Saat ini kamu belum memiliki paket belajar. Yuk, jelajahi katalog dan mulai latihan untuk persiapan SNBT-mu!"
    >
        <AnimatedMascot :src="mascot" :width="477" :height="318" class="w-full max-w-sm" />
        <NeoButton href="/catalog" icon="shopping-bag" class="w-full max-w-xs">Jelajahi Katalog Paket</NeoButton>
    </CenteredMessage>
</template>
