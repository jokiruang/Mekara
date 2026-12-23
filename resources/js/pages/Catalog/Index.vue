<script setup lang="ts">
import type { StoreProduct } from '@/repository/store/dto';
import CatalogContainer from '@/feature/catalog/container/CatalogContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';

defineProps<{ products: StoreProduct[] }>();
</script>

<template>
    <StudentLayout title="Katalog Paket Belajar" footer="full"><CatalogContainer :products="products" /></StudentLayout>
</template>
