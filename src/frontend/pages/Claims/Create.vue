<script setup lang="ts">
import ClaimFormContainer from '@/feature/student-claim/container/ClaimFormContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';
import type { StudentClaim } from '@/repository/store/dto';

defineProps<{ product: { id: number; name: string }; claim: StudentClaim | null }>();
</script>

<template>
    <StudentLayout title="Klaim Gratis"><ClaimFormContainer :product="product" :claim="claim" /></StudentLayout>
</template>
