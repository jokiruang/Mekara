<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { ref } from 'vue';
import StarToggle from '@/components/ui/StarToggle.vue';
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
    <StarToggle :active="active" :label="`Favoritkan ${product.name}`" class="size-[45px]" @toggle="toggle" />
</template>
