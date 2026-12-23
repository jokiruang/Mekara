<script setup lang="ts">
import DashboardContainer from '@/feature/dashboard/container/DashboardContainer.vue';
import StudentLayout from '@/layout/StudentLayout.vue';
import type { Notice, OwnedContent, TrackerPoint } from '@/repository/exam/dto';
import type { StudentClaim } from '@/repository/store/dto';

defineProps<{ contents: OwnedContent[]; tracker: TrackerPoint[]; notices: Notice[]; claim: StudentClaim | null }>();
</script>

<template>
    <StudentLayout title="Dashboard"
        ><DashboardContainer :contents="contents" :tracker="tracker" :notices="notices" :claim="claim"
    /></StudentLayout>
</template>
