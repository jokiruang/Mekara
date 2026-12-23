<script setup lang="ts">
import type { StoreProduct } from '@/repository/store/dto';
import ProductContainer from '@/feature/catalog/container/ProductContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';

defineProps<{ product: StoreProduct }>();
</script>

<template>
    <StudentLayout :title="product.name" footer="full"
        ><ProductContainer :key="product.id" :product="product"
    /></StudentLayout>
</template>
