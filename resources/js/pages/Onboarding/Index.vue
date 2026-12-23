<script setup lang="ts">
import OnboardingContainer from '@/feature/profile/container/OnboardingContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';

defineProps<{ name: string }>();
</script>

<template>
    <StudentLayout title="Lengkapi Profil" flowers><OnboardingContainer :name="name" /></StudentLayout>
</template>
