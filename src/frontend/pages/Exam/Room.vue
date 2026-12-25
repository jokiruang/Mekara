<script setup lang="ts">
import ExamContainer from '@/feature/exam/container/ExamContainer.vue';
import type { Room } from '@/repository/exam/dto';

defineProps<{ room: Room }>();
</script>

<template>
    <div class="min-h-dvh bg-white font-outfit"><ExamContainer :key="room.id" :room="room" /></div>
</template>
