<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';
import BaseButton from '@/components/ui/BaseButton.vue';
import BaseModal from '@/components/ui/BaseModal.vue';

const props = defineProps<{ href: string }>();
const emit = defineEmits<{ close: [] }>();
const busy = ref(false);

const logout = () =>
    router.post(props.href, {}, { onStart: () => (busy.value = true), onFinish: () => (busy.value = false) });
</script>

<template>
    <BaseModal title="Keluar dari Mekara?" @close="emit('close')">
        <p class="mt-2 text-gray-600">Kamu perlu masuk lagi dengan akun Google untuk membuka akunmu.</p>
        <div class="mt-6 flex justify-end gap-3">
            <BaseButton variant="outline" @click="emit('close')">Batal</BaseButton>
            <BaseButton variant="danger" :busy="busy" @click="logout">Keluar</BaseButton>
        </div>
    </BaseModal>
</template>
