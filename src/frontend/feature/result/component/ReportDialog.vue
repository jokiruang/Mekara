<script setup lang="ts">
import { ref } from 'vue';
import BaseModal from '@/components/ui/BaseModal.vue';
import BaseSelect from '@/components/ui/BaseSelect.vue';
import FormField from '@/components/ui/FormField.vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { kindOptions } from '@/feature/report/data';
import { reportQuestion } from '@/repository/exam/action';
import ProblemList from '@/shared/component/ProblemList.vue';

const props = defineProps<{ questionId: number }>();
const emit = defineEmits<{ close: []; done: [] }>();
const kind = ref(kindOptions[0].value);
const note = ref('');
const busy = ref(false);
const problems = ref<string[]>([]);

async function submit() {
    busy.value = true;
    const result = await reportQuestion(props.questionId, kind.value, note.value.trim());
    busy.value = false;
    problems.value = result.problems;
    if (result.ok) {
        emit('done');
    }
}
</script>

<template>
    <BaseModal title="Laporkan soal" @close="emit('close')">
        <form class="mt-4 flex flex-col gap-4" @submit.prevent="submit">
            <FormField label="Masalahnya apa?"><BaseSelect v-model="kind" :options="kindOptions" /></FormField>
            <FormField label="Catatan">
                <textarea v-model="note" rows="4" maxlength="1000" class="neo-field" placeholder="Jelaskan singkat" />
            </FormField>
            <ProblemList :problems="problems" />
            <div class="flex justify-end gap-3">
                <NeoButton variant="white" @click="emit('close')">Batal</NeoButton>
                <NeoButton type="submit" :busy="busy">Kirim Laporan</NeoButton>
            </div>
        </form>
    </BaseModal>
</template>
