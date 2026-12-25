<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import LoginPopup from '@/feature/auth/component/LoginPopup.vue';
import StudentLayout from '@/layout/StudentLayout.vue';
</script>

<template>
    <StudentLayout bare flowers><LoginPopup @close="router.visit('/')" /></StudentLayout>
</template>
