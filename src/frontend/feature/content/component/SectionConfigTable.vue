<script setup lang="ts">
import { ref } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import type { SectionConfig } from '@/repository/content/dto';
import { subtests } from '../data';

defineProps<{ withTransition: boolean }>();
const sections = defineModel<SectionConfig[]>('sections', { required: true });
const transition = defineModel<number>('transition', { required: true });

const dragged = ref<number | null>(null);

function move(from: number, to: number) {
    if (to < 0 || to >= sections.value.length || from === to) {
        return;
    }
    const next = [...sections.value];
    next.splice(to, 0, ...next.splice(from, 1));
    sections.value = next;
}

function drop(target: number) {
    if (dragged.value !== null) {
        move(dragged.value, target);
    }
    dragged.value = null;
}
</script>

<template>
    <section class="card flex flex-col gap-6">
        <h2 class="card-title">Konfigurasi Subtes</h2>
        <div class="flex flex-col gap-3 font-medium">
            <div class="flex justify-between border-b border-gray-100 pb-3">
                <span>Subtes</span>
                <span class="flex gap-2"><span class="w-20">Soal</span><span class="w-20">Menit</span></span>
            </div>
            <div
                v-for="(section, index) in sections"
                :key="section.subtest"
                class="flex flex-wrap items-center justify-between gap-3"
                :class="{ 'opacity-40': dragged === index }"
                @dragover.prevent
                @drop="drop(index)"
            >
                <div class="flex min-w-0 flex-1 items-center gap-2">
                    <button
                        type="button"
                        draggable="true"
                        class="cursor-grab"
                        :aria-label="`Pindahkan ${section.subtest.toUpperCase()}, pakai panah atas dan bawah`"
                        @dragstart="dragged = index"
                        @dragend="dragged = null"
                        @keydown.up.prevent="move(index, index - 1)"
                        @keydown.down.prevent="move(index, index + 1)"
                    >
                        <AppIcon name="drag" />
                    </button>
                    <div class="min-w-0">
                        <p>{{ section.subtest.toUpperCase() }}</p>
                        <p class="truncate text-xs text-gray-600">{{ subtests[section.subtest] }}</p>
                    </div>
                </div>
                <div class="flex shrink-0 gap-2">
                    <span class="w-20">
                        <input
                            v-model.number="section.question_target"
                            type="number"
                            min="1"
                            max="200"
                            required
                            :aria-label="`Jumlah soal ${section.subtest}`"
                            class="field font-normal"
                        />
                    </span>
                    <span class="w-20">
                        <input
                            v-model.number="section.duration_minutes"
                            type="number"
                            min="1"
                            max="300"
                            required
                            :aria-label="`Durasi ${section.subtest}`"
                            class="field font-normal"
                        />
                    </span>
                </div>
                <div v-if="section.subtest === 'lip'" class="w-full rounded-lg bg-gray-50 p-3 font-normal">
                    <label class="flex items-center gap-2">
                        <input
                            type="checkbox"
                            class="size-4 accent-blue-600"
                            :checked="section.saintek_target !== null"
                            @change="section.saintek_target = section.saintek_target === null ? 0 : null"
                        />
                        Atur jumlah soal Saintek dan Soshum
                    </label>
                    <div v-if="section.saintek_target !== null" class="mt-3 flex flex-wrap items-center gap-3">
                        <label class="flex items-center gap-2">
                            Saintek
                            <span class="w-20">
                                <input
                                    v-model.number="section.saintek_target"
                                    type="number"
                                    min="0"
                                    :max="section.question_target"
                                    required
                                    class="field"
                                />
                            </span>
                        </label>
                        <span>Soshum {{ Math.max(0, section.question_target - Number(section.saintek_target)) }}</span>
                    </div>
                    <p v-else class="mt-1 text-xs text-gray-600">Campurannya bebas selama tiap soal punya domain.</p>
                </div>
                <div v-else-if="section.subtest === 'lbi'" class="w-full rounded-lg bg-yellow-50 p-3 font-normal">
                    <p>
                        LBI sudah diganti LIP. Setelah diubah, tinjau dan pilih domain tiap soal sebelum ditandai Siap.
                    </p>
                    <button type="button" class="mt-2 font-medium text-blue-600" @click="section.subtest = 'lip'">
                        Ubah ke LIP
                    </button>
                </div>
            </div>
            <label v-if="withTransition" class="flex items-center justify-between border-t border-gray-100 pt-3">
                Waktu Transisi Antar Subtes (detik)
                <span class="w-20"
                    ><input
                        v-model.number="transition"
                        type="number"
                        min="0"
                        max="300"
                        required
                        class="field font-normal"
                /></span>
            </label>
        </div>
    </section>
</template>
