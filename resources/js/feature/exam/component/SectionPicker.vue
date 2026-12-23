<script setup lang="ts">
import NeoButton from '@/components/ui/NeoButton.vue';
import { subtestColor, subtestLabel } from '@/lib/subtest';
import type { Room } from '@/repository/exam/dto';

defineProps<{ room: Room; busy: boolean }>();
const emit = defineEmits<{ open: [section: number] }>();
</script>

<template>
    <div class="page flex max-w-[860px]! flex-col gap-6 py-10">
        <div>
            <h1 class="text-2xl leading-tight font-semibold">{{ room.title }}</h1>
            <p class="mt-1 text-base text-gray-600">
                Pilih subtes yang mau dikerjakan. Waktu mulai berjalan setelah kamu menekan Mulai.
            </p>
        </div>
        <ul class="flex flex-col gap-3">
            <li
                v-for="section in room.sections"
                :key="section.id"
                class="neo-card flex flex-wrap items-center gap-3 px-5 py-4"
            >
                <span class="size-4 rounded-full" :style="{ background: subtestColor[section.subtest] }" />
                <div class="min-w-0 flex-1">
                    <p class="text-base font-semibold">{{ subtestLabel[section.subtest] }}</p>
                    <p class="text-gray-600">{{ section.question_count }} soal, {{ section.duration_minutes }} menit</p>
                </div>
                <p v-if="section.status === 'done'" class="font-semibold text-green-600">Selesai</p>
                <NeoButton v-else icon="play" :disabled="busy" @click="emit('open', section.id)">Mulai</NeoButton>
            </li>
        </ul>
        <NeoButton href="/my-tryouts" variant="white" class="self-start">Istirahat dulu</NeoButton>
    </div>
</template>
