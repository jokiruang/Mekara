<script setup lang="ts">
import UserContainer from '@/feature/user/container/UserContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';
import type { UserRow } from '@/repository/user/dto';
import type { Paged } from '@/types';

defineProps<{ users: Paged<UserRow>; filters: Record<string, string> }>();
</script>

<template>
    <MainLayout section="User Management" title="User Management"
        ><UserContainer :users="users" :filters="filters"
    /></MainLayout>
</template>
