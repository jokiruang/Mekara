<script setup lang="ts">
import InfoContainer from '@/feature/info/container/InfoContainer.vue';
import { infoPages } from '@/feature/info/data';
import StudentLayout from '@/layout/StudentLayout.vue';

defineProps<{ topic: string }>();
</script>

<template>
    <StudentLayout :title="infoPages[topic].title" footer="full"
        ><InfoContainer :info="infoPages[topic]"
    /></StudentLayout>
</template>
