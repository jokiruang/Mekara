<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { computed, reactive, ref } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import BaseButton from '@/components/ui/BaseButton.vue';
import BaseSelect from '@/components/ui/BaseSelect.vue';
import FormField from '@/components/ui/FormField.vue';
import { createContent, updateContent } from '@/repository/content/action';
import type { ContentCategory, ContentInfo } from '@/repository/content/dto';
import PageTitle from '@/shared/component/PageTitle.vue';
import ProblemList from '@/shared/component/ProblemList.vue';
import SectionConfigTable from '../component/SectionConfigTable.vue';
import { categoryOptions, defaultSection, defaultSections, emptyContent, subtestOptions } from '../data';

const props = defineProps<{ content: ContentInfo | null }>();

const form = reactive<ContentInfo>(props.content ? JSON.parse(JSON.stringify(props.content)) : emptyContent());
const problems = ref<string[]>([]);
const busy = ref(false);

const category = computed({
    get: () => form.category,
    set: (value: string) => {
        form.category = value as ContentCategory;
        form.sections = defaultSections(form.category);
    },
});
const subtest = computed({
    get: () => form.sections[0]?.subtest ?? 'pu',
    set: (value: string) => (form.sections = [defaultSection(value)]),
});

async function submit() {
    busy.value = true;
    const result = form.id ? await updateContent(form.id, form) : await createContent(form);
    busy.value = false;
    problems.value = result.problems;
    if (result.ok) {
        router.visit(`/admin/contents/${result.id}/questions`);
    }
}
</script>

<template>
    <PageTitle
        :title="form.id ? 'Edit TryOut' : 'Buat TryOut Baru'"
        subtitle="Buat konten tryout baru, atur subtes, dan tambahkan soal sesuai kebutuhan"
    />
    <form class="flex flex-col gap-6" @submit.prevent="submit">
        <section class="card flex flex-col gap-6">
            <h2 class="card-title">Informasi TryOut</h2>
            <div class="flex flex-col gap-6 md:flex-row">
                <FormField label="Nama TryOut">
                    <input v-model="form.title" required maxlength="200" class="field" placeholder="Simulasi TO 001" />
                </FormField>
                <FormField label="Kategori TryOut">
                    <BaseSelect v-model="category" :options="categoryOptions" :disabled="form.id !== null" />
                </FormField>
                <FormField v-if="form.category === 'subtes'" label="Subtes">
                    <BaseSelect v-model="subtest" :options="subtestOptions" :disabled="form.id !== null" />
                </FormField>
                <FormField label="Kode Tryout">
                    <span class="field flex items-center justify-between bg-gray-50">
                        {{ form.code || 'Dibuat otomatis' }}
                        <AppIcon name="lock" :size="16" />
                    </span>
                </FormField>
            </div>
            <FormField label="Deskripsi Internal">
                <input
                    v-model="form.internal_note"
                    maxlength="500"
                    class="field"
                    placeholder="Tambahkan catatan mengenai konten tryout..."
                />
            </FormField>
        </section>
        <SectionConfigTable
            v-model:sections="form.sections"
            v-model:transition="form.transition_seconds"
            :with-transition="form.category === 'simulasi'"
        />
        <ProblemList :problems="problems" />
        <div class="flex justify-end gap-4">
            <BaseButton variant="outline" icon="close" @click="router.visit('/admin/contents')">Cancel</BaseButton>
            <BaseButton type="submit" :busy="busy">Lanjutkan</BaseButton>
        </div>
    </form>
</template>
