<script setup lang="ts">
import bag from '@/assets/landing/bag-large.svg';
import NeoButton from '@/components/ui/NeoButton.vue';
</script>

<template>
    <div
        class="flex flex-col items-center justify-center gap-6 rounded-xl border-2 border-dashed border-gray-100 p-6 text-center"
    >
        <img :src="bag" alt="" width="80" height="80" />
        <div>
            <h3 class="text-2xl leading-tight font-semibold">Butuh latihan lagi?</h3>
            <p class="mt-2 text-base text-gray-600">Temukan paket belajar lainnya di katalog</p>
        </div>
        <NeoButton href="/catalog" variant="yellow" icon="shopping-bag" class="w-full">Jelajahi Katalog</NeoButton>
    </div>
</template>
