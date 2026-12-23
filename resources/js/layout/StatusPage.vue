<script setup lang="ts">
import barrier from '@/assets/landing/barrier.webp';
import cone from '@/assets/landing/cone.webp';
import BrandLogo from '@/shared/component/BrandLogo.vue';
import CenteredMessage from '@/shared/component/CenteredMessage.vue';
import StudentLayout from './StudentLayout.vue';

defineProps<{ lead: string; highlight: string; text: string; openLinks?: string[] }>();
</script>

<template>
    <StudentLayout :title="lead" footer="full" flowers bare :open-links="openLinks">
        <img
            :src="cone"
            alt=""
            width="204"
            height="136"
            class="absolute top-10 left-[6%] w-28 -rotate-[28.3deg] lg:top-[310px] lg:left-[calc(50%-498px)] lg:w-[204px]"
        />
        <img
            :src="barrier"
            alt=""
            width="267"
            height="89"
            class="absolute top-12 right-[6%] w-32 rotate-[23.09deg] lg:top-[123px] lg:right-auto lg:left-[calc(50%+241px)] lg:w-[267px]"
        />
        <CenteredMessage :lead="lead" :highlight="highlight" :text="text" class="pt-[152px]!">
            <template #top><BrandLogo /></template>
            <div class="flex w-full flex-col justify-center gap-4 sm:w-auto sm:flex-row sm:*:w-[210px]">
                <slot />
            </div>
        </CenteredMessage>
    </StudentLayout>
</template>
