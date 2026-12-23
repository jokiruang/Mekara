<script setup lang="ts">
import { ref } from 'vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { subtestLabel } from '@/lib/subtest';
import type { Room } from '@/repository/exam/dto';
import CenteredMessage from '@/shared/component/CenteredMessage.vue';
import ProblemList from '@/shared/component/ProblemList.vue';
import QuestionView from '@/shared/question/QuestionView.vue';
import ConfirmDialog from '@/shared/reusable-confirm/ConfirmDialog.vue';
import ExamHeader from '../component/ExamHeader.vue';
import QuestionNavigator from '../component/QuestionNavigator.vue';
import SectionPicker from '../component/SectionPicker.vue';
import { useControllerExam } from '../util/use-controller-exam';

const props = defineProps<{ room: Room }>();
const exam = useControllerExam(props.room);
const { room, drafts, index, question, draft, active, waiting, remaining, running, locked } = exam;
const { saveState, summary, problems, busy } = exam;
const finishing = ref(false);
</script>

<template>
    <ExamHeader
        :remaining="active && waiting === 0 ? remaining : null"
        :can-finish="running && room.owned"
        :save-state="running && room.owned ? saveState : undefined"
        @finish="finishing = true"
    />
    <main>
        <CenteredMessage
            v-if="active && !room.owned"
            lead="Ujian ini dibuka di"
            highlight="perangkat lain"
            text="Lanjutkan di sini kalau kamu mau pindah perangkat. Perangkat sebelumnya tidak bisa menjawab lagi, dan waktu tetap berjalan."
        >
            <NeoButton :busy="busy" @click="exam.claimDevice">Lanjutkan di Perangkat Ini</NeoButton>
        </CenteredMessage>
        <CenteredMessage
            v-else-if="active && waiting > 0"
            lead="Subtes berikutnya"
            :highlight="subtestLabel[active.subtest]"
            :text="`${active.question_count} soal, ${active.duration_minutes} menit. Dimulai otomatis dalam ${waiting} detik.`"
        />
        <SectionPicker v-else-if="!active" :room="room" :busy="busy" @open="exam.open" />
        <div v-else-if="question" class="page grid gap-6 py-6 lg:grid-cols-[1fr_320px] lg:py-10">
            <section class="neo-card flex flex-col gap-6 p-5 sm:p-6">
                <div class="flex flex-wrap items-center justify-between gap-3 border-b border-gray-100 pb-4">
                    <h1 class="text-xl leading-tight font-semibold">
                        Soal {{ index + 1 }}<span class="font-normal text-gray-500">/{{ room.questions.length }}</span>
                    </h1>
                    <p class="text-gray-600">{{ room.title }}, {{ subtestLabel[active.subtest] }}</p>
                </div>
                <p v-if="saveState === 'offline'" role="alert" class="rounded-lg bg-red-50 px-4 py-3 text-red-600">
                    Koneksi terputus. Jawaban dikunci sementara dan akan dikirim ulang otomatis. Jangan tutup halaman
                    ini.
                </p>
                <ProblemList :problems="problems" />
                <QuestionView
                    :key="question.id"
                    :question="question"
                    :disabled="locked"
                    :model-value="draft?.answer ?? null"
                    @update:model-value="exam.setAnswer"
                />
                <div class="mt-auto grid grid-cols-2 gap-3 border-t border-gray-100 pt-5 sm:grid-cols-3">
                    <NeoButton variant="white" :disabled="index === 0" @click="index--">Sebelumnya</NeoButton>
                    <NeoButton
                        :variant="draft?.flagged ? 'yellow' : 'white'"
                        :aria-pressed="Boolean(draft?.flagged)"
                        :disabled="locked"
                        class="order-last col-span-2 sm:order-none sm:col-span-1"
                        @click="exam.toggleFlag"
                        >Ragu-ragu</NeoButton
                    >
                    <NeoButton :disabled="index === room.questions.length - 1" @click="index++">Selanjutnya</NeoButton>
                </div>
            </section>
            <aside class="neo-card self-start p-5 lg:sticky lg:top-24">
                <h2 class="mb-4 text-base font-semibold">Nomor Soal</h2>
                <QuestionNavigator v-model="index" :questions="room.questions" :drafts="drafts" />
            </aside>
        </div>
        <CenteredMessage v-else lead="Menyiapkan" highlight="soal..." text="Tunggu sebentar, soal sedang dimuat." />
    </main>
    <ConfirmDialog
        v-if="finishing"
        title="Selesaikan subtes ini?"
        :message="`${summary.answered} soal dijawab, ${summary.blank} kosong, ${summary.flagged} ragu-ragu. Setelah selesai, subtes ini tidak bisa dibuka lagi.`"
        confirm-label="Selesaikan"
        :run="exam.finish"
        @close="finishing = false"
        @done="finishing = false"
    />
</template>
