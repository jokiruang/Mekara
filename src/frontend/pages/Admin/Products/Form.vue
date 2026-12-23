<script setup lang="ts">
import ProductFormContainer from '@/feature/product/container/ProductFormContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { ProductForm } from '@/repository/product/dto';

defineProps<{ product: ProductForm | null }>();
</script>

<template>
    <MainLayout section="Product & Sales" title="Product List"><ProductFormContainer :product="product" /></MainLayout>
</template>
