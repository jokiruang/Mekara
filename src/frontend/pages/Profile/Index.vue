<script setup lang="ts">
import ProfileContainer from '@/feature/profile/container/ProfileContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';

defineProps<{
    profile: {
        name: string;
        email: string;
        school: string | null;
        domicile: string | null;
        referral_source: string | null;
    };
}>();
</script>

<template>
    <StudentLayout title="Profil Saya"><ProfileContainer :profile="profile" /></StudentLayout>
</template>
