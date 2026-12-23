<script setup lang="ts">
import { onMounted, ref, watch } from 'vue';
import BaseButton from '@/components/ui/BaseButton.vue';
import BaseModal from '@/components/ui/BaseModal.vue';
import { getJson } from '@/lib/api';
import type { ProductItem } from '@/repository/product/dto';
import ReSearchBar from '@/shared/reusable-search/ReSearchBar.vue';

const props = defineProps<{ exclude: number[]; productId?: number | null; source: string }>();
const emit = defineEmits<{ close: []; pick: [item: ProductItem] }>();

const search = ref('');
const items = ref<ProductItem[]>([]);
const loading = ref(true);
let timer: ReturnType<typeof setTimeout> | undefined;

async function load() {
    const params = new URLSearchParams({ q: search.value });
    if (props.productId) {
        params.set('product_id', String(props.productId));
    }
    const found = (await getJson<ProductItem[]>(`${props.source}?${params}`)) ?? [];
    items.value = found.filter((item) => !props.exclude.includes(item.content_id));
    loading.value = false;
}

watch(search, () => {
    clearTimeout(timer);
    timer = setTimeout(() => void load(), 300);
});
onMounted(load);
</script>

<template>
    <BaseModal title="Pilih konten" @close="emit('close')">
        <div class="mt-4 flex flex-col gap-4">
            <ReSearchBar v-model="search" placeholder="Cari nama atau kode konten" />
            <ul class="max-h-80 divide-y divide-gray-100 overflow-y-auto">
                <li v-for="item in items" :key="item.content_id">
                    <button
                        type="button"
                        class="w-full rounded-md px-3 py-2 text-left hover:bg-gray-50"
                        @click="emit('pick', item)"
                    >
                        <span class="block font-medium">{{ item.title }}</span>
                        <span class="block text-xs text-gray-600">{{ item.code }} · {{ item.category }}</span>
                    </button>
                </li>
                <li v-if="items.length === 0" class="py-8 text-center text-gray-400">
                    {{ loading ? 'Memuat...' : 'Tidak ada konten yang bisa dipilih.' }}
                </li>
            </ul>
            <BaseButton variant="outline" class="self-end" @click="emit('close')">Tutup</BaseButton>
        </div>
    </BaseModal>
</template>
