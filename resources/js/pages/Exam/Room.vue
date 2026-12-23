<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import ExamContainer from '@/feature/exam/container/ExamContainer.vue';
import type { Room } from '@/repository/exam/dto';

defineProps<{ room: Room }>();
</script>

<template>
    <Head :title="room.title" />
    <div class="min-h-dvh bg-white font-outfit"><ExamContainer :key="room.id" :room="room" /></div>
</template>
