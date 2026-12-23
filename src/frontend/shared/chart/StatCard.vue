<script setup lang="ts">
import iconBag from '@/assets/icons/stat-bag.svg';
import iconHistory from '@/assets/icons/stat-history.svg';
import iconPerson from '@/assets/icons/stat-person.svg';
import iconWallet from '@/assets/icons/stat-wallet.svg';

defineProps<{ label: string; value: string; note: string; icon: 'person' | 'wallet' | 'bag' | 'history' }>();

const icons = {
    person: { src: iconPerson, tile: 'bg-blue-50' },
    wallet: { src: iconWallet, tile: 'bg-orange-50' },
    bag: { src: iconBag, tile: 'bg-purple-50' },
    history: { src: iconHistory, tile: 'bg-yellow-50' },
};
</script>

<template>
    <div class="rounded-lg border border-gray-100 p-4">
        <div class="flex items-start justify-between gap-2">
            <p class="font-medium text-gray-600">{{ label }}</p>
            <span class="flex size-8 shrink-0 items-center justify-center rounded-md" :class="icons[icon].tile">
                <img :src="icons[icon].src" alt="" width="16" height="16" />
            </span>
        </div>
        <p class="mt-2 text-[28px] leading-tight font-semibold sm:text-[32px]">{{ value }}</p>
        <p class="mt-1 text-xs text-gray-600">{{ note }}</p>
    </div>
</template>
