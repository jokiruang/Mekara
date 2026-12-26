<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { reactive, ref } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import FormField from '@/components/ui/FormField.vue';
import { saveOnboarding } from '@/repository/student/action';
import HighlightTitle from '@/shared/component/HighlightTitle.vue';
import ProblemList from '@/shared/component/ProblemList.vue';
import { sourceOptions } from '../data';

const props = defineProps<{ name: string }>();
const form = reactive({ name: props.name, school: '', domicile: '', source: '' });
const busy = ref(false);
const problems = ref<string[]>([]);

async function submit() {
    busy.value = true;
    const result = await saveOnboarding(form);
    busy.value = false;
    problems.value = result.problems;
    if (result.ok) {
        router.visit('/my-tryouts');
    }
}
</script>

<template>
    <div class="page flex max-w-[740px]! flex-col items-center gap-8 py-12">
        <HighlightTitle lead="Kenalan dulu," highlight="yuk!" class="items-center" />
        <form class="neo-card flex w-full flex-col gap-5 p-6" @submit.prevent="submit">
            <FormField label="Nama Lengkap"
                ><input v-model="form.name" required maxlength="100" autocomplete="name" class="neo-field"
            /></FormField>
            <FormField label="Asal Sekolah"
                ><input v-model="form.school" required maxlength="150" class="neo-field" placeholder="SMAN 1 Malang"
            /></FormField>
            <FormField label="Domisili"
                ><input
                    v-model="form.domicile"
                    required
                    maxlength="150"
                    class="neo-field"
                    placeholder="Kota atau kabupaten"
            /></FormField>
            <FormField label="Dari mana kamu mengetahui Mekara?">
                <span class="relative block">
                    <select v-model="form.source" required class="neo-field appearance-none pr-10">
                        <option value="" disabled>Pilih salah satu</option>
                        <option v-for="option in sourceOptions" :key="option.value" :value="option.value">
                            {{ option.label }}
                        </option>
                    </select>
                    <AppIcon
                        name="chevron-down"
                        class="pointer-events-none absolute top-1/2 right-4 -translate-y-1/2"
                    />
                </span>
            </FormField>
            <ProblemList :problems="problems" />
            <NeoButton type="submit" class="self-end" :busy="busy">Simpan dan Lanjut</NeoButton>
        </form>
    </div>
</template>
