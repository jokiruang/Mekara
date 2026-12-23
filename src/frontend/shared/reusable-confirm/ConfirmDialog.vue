<script setup lang="ts">
import { ref } from 'vue';
import BaseButton from '@/components/ui/BaseButton.vue';
import BaseModal from '@/components/ui/BaseModal.vue';
import FormField from '@/components/ui/FormField.vue';
import ProblemList from '@/shared/component/ProblemList.vue';
import type { ApiResult } from '@/types';

const props = withDefaults(
    defineProps<{
        title: string;
        message: string;
        confirmLabel?: string;
        withReason?: boolean;
        danger?: boolean;
        run: (reason: string) => Promise<ApiResult>;
    }>(),
    { confirmLabel: 'Lanjutkan' },
);
const emit = defineEmits<{ close: []; done: [result: ApiResult] }>();

const reason = ref('');
const busy = ref(false);
const failure = ref<ApiResult | null>(null);

async function submit() {
    busy.value = true;
    const result = await props.run(reason.value.trim());
    busy.value = false;
    if (result.ok) {
        emit('done', result);
    } else {
        failure.value = result;
    }
}
</script>

<template>
    <BaseModal :title="title" @close="emit('close')">
        <form class="mt-3 flex flex-col gap-5" @submit.prevent="submit">
            <p class="text-gray-600">{{ message }}</p>
            <slot />
            <FormField v-if="withReason" label="Alasan">
                <textarea
                    v-model="reason"
                    required
                    rows="3"
                    maxlength="500"
                    class="field"
                    placeholder="Tulis alasan aksi ini"
                />
            </FormField>
            <ProblemList v-if="failure" :problems="failure.problems" :reauth="failure.reauth" />
            <div class="flex justify-end gap-4">
                <BaseButton variant="outline" @click="emit('close')">Batal</BaseButton>
                <BaseButton type="submit" :variant="danger ? 'danger' : 'primary'" :busy="busy">{{
                    confirmLabel
                }}</BaseButton>
            </div>
        </form>
    </BaseModal>
</template>
