<script setup lang="ts">
import TransactionContainer from '@/feature/transaction/container/TransactionContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { TransactionRow } from '@/repository/transaction/dto';
import type { Option, Paged } from '@/types';

defineProps<{ transactions: Paged<TransactionRow>; filters: Record<string, string>; products: Option[] }>();
</script>

<template>
    <MainLayout section="Product & Sales" title="Transactions"
        ><TransactionContainer :transactions="transactions" :filters="filters" :products="products"
    /></MainLayout>
</template>
