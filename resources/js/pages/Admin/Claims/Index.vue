<script setup lang="ts">
import ClaimContainer from '@/feature/claim/container/ClaimContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { ClaimRow } from '@/repository/claim/dto';
import type { Option, Paged } from '@/types';

defineProps<{ claims: Paged<ClaimRow>; filters: Record<string, string>; products: Option[] }>();
</script>

<template>
    <MainLayout section="Product & Sales" title="Free Claim"
        ><ClaimContainer :claims="claims" :filters="filters" :products="products"
    /></MainLayout>
</template>
