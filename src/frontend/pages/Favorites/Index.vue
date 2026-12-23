<script setup lang="ts">
import FavoriteContainer from '@/feature/favorite/container/FavoriteContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';
import type { ReviewQuestion } from '@/repository/exam/dto';
import type { StoreProduct } from '@/repository/store/dto';

defineProps<{ products: StoreProduct[]; groups: { title: string; questions: ReviewQuestion[] }[] }>();
</script>

<template>
    <StudentLayout title="Favorit"><FavoriteContainer :products="products" :groups="groups" /></StudentLayout>
</template>
