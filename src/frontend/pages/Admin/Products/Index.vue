<script setup lang="ts">
import ProductContainer from '@/feature/product/container/ProductContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { ProductRow } from '@/repository/product/dto';
import type { Paged } from '@/types';

defineProps<{ products: Paged<ProductRow>; filters: Record<string, string> }>();
</script>

<template>
    <MainLayout section="Product & Sales" title="Product List"
        ><ProductContainer :products="products" :filters="filters"
    /></MainLayout>
</template>
