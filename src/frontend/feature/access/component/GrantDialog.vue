<script setup lang="ts">
import { computed, ref } from 'vue';
import BaseSelect from '@/components/ui/BaseSelect.vue';
import FormField from '@/components/ui/FormField.vue';
import { grantAccess } from '@/repository/access/action';
import ConfirmDialog from '@/shared/reusable-confirm/ConfirmDialog.vue';
import type { ApiResult, Option } from '@/types';

const props = defineProps<{ products: Option[]; contents: Option[] }>();
const emit = defineEmits<{ close: []; done: [result: ApiResult] }>();

const email = ref('');
const target = ref('product');
const targetId = ref('');
const options = computed(() => (target.value === 'product' ? props.products : props.contents));

function run(reason: string): Promise<ApiResult> {
    if (!targetId.value) {
        return Promise.resolve({ ok: false, problems: ['Pilih produk atau konten dulu.'] });
    }
    return grantAccess(email.value, target.value as 'product' | 'content', Number(targetId.value), reason);
}
</script>

<template>
    <ConfirmDialog
        title="Beri akses manual"
        message="Akses langsung aktif di akun siswa. Kuota percobaan tetap 5 kali per konten."
        confirm-label="Beri akses"
        with-reason
        :run="run"
        @close="emit('close')"
        @done="emit('done', $event)"
    >
        <FormField label="Email siswa"
            ><input v-model="email" type="email" required class="field" placeholder="siswa@gmail.com"
        /></FormField>
        <FormField label="Jenis akses">
            <BaseSelect
                v-model="target"
                :options="[
                    { value: 'product', label: 'Satu produk' },
                    { value: 'content', label: 'Satu konten' },
                ]"
                @change="targetId = ''"
            />
        </FormField>
        <FormField :label="target === 'product' ? 'Produk' : 'Konten'">
            <BaseSelect v-model="targetId" placeholder="Pilih" :options="options" />
        </FormField>
    </ConfirmDialog>
</template>
