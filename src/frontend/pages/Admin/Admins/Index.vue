<script setup lang="ts">
import AdminContainer from '@/feature/admin/container/AdminContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { AdminRow } from '@/repository/admin/dto';
import type { Paged } from '@/types';

defineProps<{ admins: Paged<AdminRow>; filters: Record<string, string> }>();
</script>

<template>
    <MainLayout section="User Management" title="Admin Management"
        ><AdminContainer :admins="admins" :filters="filters"
    /></MainLayout>
</template>
