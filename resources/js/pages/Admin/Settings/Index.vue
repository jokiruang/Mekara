<script setup lang="ts">
import SettingContainer from '@/feature/setting/container/SettingContainer.vue';
import MainLayout from '@/layout/MainLayout.vue';

defineProps<{ maintenance: boolean; coming_soon: boolean }>();
</script>

<template>
    <MainLayout section="System Management" title="Settings"
        ><SettingContainer :maintenance="maintenance" :coming-soon="coming_soon"
    /></MainLayout>
</template>
