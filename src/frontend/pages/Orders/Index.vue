<script setup lang="ts">
import OrderListContainer from '@/feature/order/container/OrderListContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';
import type { StudentOrder } from '@/repository/store/dto';

defineProps<{ orders: StudentOrder[] }>();
</script>

<template>
    <StudentLayout><OrderListContainer :orders="orders" /></StudentLayout>
</template>
