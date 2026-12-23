<script setup lang="ts">
import AccessContainer from '@/feature/access/container/AccessContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { AccessRow } from '@/repository/access/dto';
import type { Option, Paged } from '@/types';

defineProps<{
    entitlements: Paged<AccessRow>;
    filters: Record<string, string>;
    products: Option[];
    contents: Option[];
}>();
</script>

<template>
    <MainLayout section="Product & Sales" title="Tryout Access"
        ><AccessContainer :entitlements="entitlements" :filters="filters" :products="products" :contents="contents"
    /></MainLayout>
</template>
