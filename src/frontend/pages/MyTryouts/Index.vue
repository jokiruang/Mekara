<script setup lang="ts">
import TryoutListContainer from '@/feature/tryout/container/TryoutListContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';
import type { Notice, OwnedContent } from '@/repository/exam/dto';
import type { StudentClaim } from '@/repository/store/dto';

defineProps<{
    contents: OwnedContent[];
    max_attempts: number;
    notices: Notice[];
    claim: StudentClaim | null;
}>();
</script>

<template>
    <StudentLayout
        ><TryoutListContainer :contents="contents" :max-attempts="max_attempts" :notices="notices" :claim="claim"
    /></StudentLayout>
</template>
