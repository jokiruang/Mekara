<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { ref } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import { usePopup } from '@/hooks/use-popup';
import { toggleProductFavorite } from '@/repository/store/action';
import type { StoreProduct } from '@/repository/store/dto';

const props = defineProps<{ product: StoreProduct }>();
const active = ref(props.product.favorite);
const page = usePage();
const popup = usePopup();

async function toggle() {
    if (page.props.auth.user?.role !== 'user') {
        popup.open('masuk');
        return;
    }
    active.value = !active.value;
    if (!(await toggleProductFavorite(props.product.id)).ok) {
        active.value = !active.value;
    }
}
</script>

<template>
    <button
        type="button"
        :aria-label="`Favoritkan ${product.name}`"
        :aria-pressed="active"
        class="flex size-[45px] shrink-0 items-center justify-center rounded-lg border border-r-2 border-b-2 border-gray-800 bg-white hover:bg-gray-50"
        @click="toggle"
    >
        <AppIcon :name="active ? 'star' : 'star-outline'" :class="{ 'text-yellow-200': active }" />
    </button>
</template>
