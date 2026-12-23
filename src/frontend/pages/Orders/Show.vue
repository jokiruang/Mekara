<script setup lang="ts">
import OrderContainer from '@/feature/order/container/OrderContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';
import type { StudentOrder } from '@/repository/store/dto';

defineProps<{ order: StudentOrder }>();
</script>

<template>
    <StudentLayout :title="order.invoice" flowers><OrderContainer :key="order.id" :order="order" /></StudentLayout>
</template>
