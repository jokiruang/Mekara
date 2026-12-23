<script setup lang="ts">
import NeoButton from '@/components/ui/NeoButton.vue';
import { persen } from '@/lib/format';
import { categoryLabel } from '@/lib/subtest';
import type { OwnedContent } from '@/repository/exam/dto';
import ProgressBar from '@/shared/component/ProgressBar.vue';

defineProps<{ content: OwnedContent; maxAttempts: number }>();
</script>

<template>
    <article class="neo-card flex flex-col gap-5 p-6">
        <span class="neo-badge self-start">{{ categoryLabel[content.category] }}</span>
        <div class="flex-1">
            <h3 class="text-2xl leading-tight font-semibold">{{ content.title }}</h3>
            <p class="mt-1 text-base text-gray-600">{{ content.product_name ?? 'Akses dari Admin' }}</p>
            <p class="mt-1 text-gray-600">{{ content.question_count }} soal, {{ content.duration_minutes }} menit</p>
        </div>
        <div class="flex flex-col gap-3 border-t border-gray-100 pt-5 text-gray-600">
            <ProgressBar :value="(content.attempts_used / maxAttempts) * 100" :label="`Percobaan ${content.title}`" />
            <p class="flex justify-between gap-2">
                <span>{{ content.attempts_used }}/{{ maxAttempts }} percobaan</span>
                <span v-if="content.best_accuracy !== null">Terbaik {{ persen(content.best_accuracy) }}</span>
            </p>
        </div>
        <NeoButton
            :href="content.active_attempt_id ? `/exam/${content.active_attempt_id}` : `/my-tryouts/${content.id}`"
            icon="play"
            >{{ content.active_attempt_id ? 'Lanjutkan' : 'Buka Tryout' }}</NeoButton
        >
    </article>
</template>
