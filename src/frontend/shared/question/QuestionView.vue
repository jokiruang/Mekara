<script setup lang="ts">
import { computed } from 'vue';
import type { Answer, ExamQuestion } from '@/repository/exam/dto';
import RichText from './RichText.vue';

const props = defineProps<{
    question: ExamQuestion;
    disabled?: boolean;
    /** Kunci hanya diberikan di halaman review, materi, dan preview. */
    solution?: { options: string[]; statements: (boolean | null)[]; key: string };
}>();
const model = defineModel<Answer>({ default: null });

const chosen = computed(() => (Array.isArray(model.value) ? model.value : [model.value]) as unknown[]);
const locked = computed(() => props.disabled || Boolean(props.solution));

function choose(label: string) {
    if (props.question.kind === 'pg') {
        model.value = model.value === label ? null : label;
        return;
    }
    const picked = (model.value as string[] | null) ?? [];
    const next = picked.includes(label) ? picked.filter((item) => item !== label) : [...picked, label].sort();
    model.value = next.length ? next : null;
}

function judge(index: number, value: boolean) {
    const current = (model.value as (boolean | null)[] | null) ?? props.question.statements.map(() => null);
    model.value = props.question.statements.map((_, i) => (i === index ? value : (current[i] ?? null)));
}

function type(event: Event) {
    model.value = (event.target as HTMLInputElement).value.trim() || null;
}

function optionClass(label: string) {
    if (props.solution?.options.includes(label)) {
        return 'border-green-400 bg-green-50/40';
    }
    if (chosen.value.includes(label)) {
        return props.solution ? 'border-red-400 bg-red-50' : 'border-blue-600 bg-blue-50';
    }
    return 'border-gray-100';
}
</script>

<template>
    <div class="flex flex-col gap-5 text-base">
        <RichText v-if="question.stimulus" :text="question.stimulus" class="rounded-lg bg-gray-50/50 p-4" />
        <img
            v-if="question.image_url"
            :src="question.image_url"
            alt="Gambar soal"
            class="max-h-96 max-w-full self-start rounded-lg object-contain"
        />
        <RichText :text="question.body" />

        <ul v-if="question.options.length" class="flex flex-col gap-3">
            <li v-for="option in question.options" :key="option.label">
                <button
                    type="button"
                    :role="question.kind === 'pg' ? 'radio' : 'checkbox'"
                    :aria-checked="chosen.includes(option.label)"
                    :disabled="locked"
                    class="flex w-full items-start gap-3 rounded-lg border-2 p-3 text-left"
                    :class="[optionClass(option.label), { 'hover:border-blue-300': !locked }]"
                    @click="choose(option.label)"
                >
                    <span
                        class="flex size-7 shrink-0 items-center justify-center border text-sm font-semibold"
                        :class="[
                            question.kind === 'pg' ? 'rounded-full' : 'rounded-md',
                            chosen.includes(option.label)
                                ? 'border-blue-600 bg-blue-600 text-white'
                                : 'border-gray-300 bg-white',
                        ]"
                        >{{ option.label }}</span
                    >
                    <RichText :text="option.body" class="min-w-0 flex-1 pt-0.5" />
                </button>
            </li>
        </ul>

        <ul v-if="question.statements.length" class="flex flex-col gap-3">
            <li
                v-for="(statement, index) in question.statements"
                :key="index"
                class="flex flex-col gap-3 rounded-lg border border-gray-100 p-3 sm:flex-row sm:items-center"
            >
                <RichText :text="statement" class="min-w-0 flex-1" />
                <div role="radiogroup" :aria-label="`Jawaban pernyataan ${index + 1}`" class="flex gap-2">
                    <button
                        v-for="value in [true, false]"
                        :key="String(value)"
                        type="button"
                        role="radio"
                        :aria-checked="chosen[index] === value"
                        :disabled="locked"
                        class="min-h-10 flex-1 rounded-lg border-2 px-4 text-sm font-semibold sm:flex-none"
                        :class="[
                            chosen[index] === value ? 'bg-blue-600 text-white' : 'bg-white',
                            solution && solution.statements[index] === value
                                ? 'border-green-400'
                                : chosen[index] === value
                                  ? solution
                                      ? 'border-red-400'
                                      : 'border-blue-600'
                                  : 'border-gray-100',
                        ]"
                        @click="judge(index, value)"
                    >
                        {{ value ? 'Benar' : 'Salah' }}
                    </button>
                </div>
            </li>
        </ul>

        <label v-if="question.kind === 'isian_angka'" class="flex max-w-xs flex-col gap-2 font-medium">
            Jawaban (angka)
            <input
                :value="model ?? ''"
                :disabled="locked"
                inputmode="decimal"
                maxlength="30"
                autocomplete="off"
                class="neo-field"
                placeholder="Contoh: 2,5"
                @input="type"
            />
        </label>
        <p v-if="solution" class="font-semibold">Kunci: {{ solution.key }}</p>
    </div>
</template>
