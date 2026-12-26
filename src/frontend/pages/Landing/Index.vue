<script setup lang="ts">
import type { StoreProduct } from '@/repository/store/dto';
import LandingContainer from '@/feature/landing/container/LandingContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';

defineProps<{ products: StoreProduct[] }>();
</script>

<template>
    <StudentLayout footer="full"><LandingContainer :products="products" /></StudentLayout>
</template>
