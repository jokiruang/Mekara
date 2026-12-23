<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { reactive, ref } from 'vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import FormField from '@/components/ui/FormField.vue';
import { saveProfile } from '@/repository/student/action';
import ProblemList from '@/shared/component/ProblemList.vue';
import { sourceOptions } from '../data';

export interface Profile {
    name: string;
    email: string;
    school: string | null;
    domicile: string | null;
    referral_source: string | null;
}
const props = defineProps<{ profile: Profile }>();
const form = reactive({
    name: props.profile.name,
    school: props.profile.school ?? '',
    domicile: props.profile.domicile ?? '',
});
const source = sourceOptions.find((option) => option.value === props.profile.referral_source)?.label ?? '-';
const busy = ref(false);
const saved = ref(false);
const problems = ref<string[]>([]);

async function submit() {
    busy.value = true;
    saved.value = false;
    const result = await saveProfile(form);
    busy.value = false;
    problems.value = result.problems;
    saved.value = result.ok;
    if (result.ok) {
        router.reload();
    }
}
</script>

<template>
    <div class="page max-w-[740px]! py-10">
        <h1 class="page-title mb-6">Profil Saya</h1>
        <form
            class="grid gap-5 rounded-lg border border-r-2 border-b-2 border-gray-400 p-6 sm:grid-cols-2"
            @submit.prevent="submit"
        >
            <FormField label="Nama Lengkap" class="sm:col-span-2"
                ><input v-model="form.name" required maxlength="100" autocomplete="name" class="neo-field"
            /></FormField>
            <FormField label="Asal Sekolah" class="sm:col-span-2"
                ><input v-model="form.school" required maxlength="150" class="neo-field"
            /></FormField>
            <FormField label="Domisili"
                ><input v-model="form.domicile" required maxlength="150" class="neo-field"
            /></FormField>
            <FormField label="Email"><input :value="profile.email" disabled class="neo-field" /></FormField>
            <FormField label="Dari mana kamu mengetahui Mekara?" class="sm:col-span-2"
                ><input :value="source" disabled class="neo-field"
            /></FormField>
            <ProblemList :problems="problems" class="sm:col-span-2" />
            <div class="flex items-center justify-end gap-4 sm:col-span-2">
                <p v-if="saved" role="status" class="font-medium text-green-600">Profil tersimpan.</p>
                <NeoButton type="submit" :busy="busy">Simpan Profil</NeoButton>
            </div>
        </form>
    </div>
</template>
