<script setup lang="ts">
import TryoutListContainer from '@/feature/tryout/container/TryoutListContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';
import type { OwnedContent } from '@/repository/exam/dto';

defineProps<{ contents: OwnedContent[]; max_attempts: number }>();
</script>

<template>
    <StudentLayout title="Paket Saya"
        ><TryoutListContainer :contents="contents" :max-attempts="max_attempts"
    /></StudentLayout>
</template>
