<script setup lang="ts">
defineProps<{ problems: string[]; reauth?: boolean }>();

function reauthUrl() {
    return `/admin/reauth?kembali=${encodeURIComponent(window.location.pathname + window.location.search)}`;
}
</script>

<template>
    <div v-if="problems.length" role="alert" class="motion-alert rounded-lg bg-red-50 px-4 py-3 text-red-600">
        <p v-if="problems.length === 1">{{ problems[0] }}</p>
        <ul v-else class="list-disc space-y-1 pl-5">
            <li v-for="problem in problems" :key="problem">{{ problem }}</li>
        </ul>
        <a v-if="reauth" :href="reauthUrl()" class="mt-2 inline-block font-semibold underline">
            Konfirmasi ulang dengan Google
        </a>
    </div>
</template>
