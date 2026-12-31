<script setup lang="ts">
import { ref } from 'vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import { subtestLabel } from '@/lib/subtest';
import type { Room } from '@/repository/exam/dto';
import CenteredMessage from '@/shared/component/CenteredMessage.vue';
import ProblemList from '@/shared/component/ProblemList.vue';
import QuestionWorkspace from '@/shared/question/QuestionWorkspace.vue';
import ConfirmDialog from '@/shared/reusable-confirm/ConfirmDialog.vue';
import ExamHeader from '../component/ExamHeader.vue';
import SectionPicker from '../component/SectionPicker.vue';
import { useControllerExam } from '../util/use-controller-exam';

const props = defineProps<{ room: Room }>();
const exam = useControllerExam(props.room);
const { room, drafts, index, question, active, waiting, remaining, running, locked } = exam;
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
        <QuestionWorkspace
            v-else-if="question"
            v-model:index="index"
            :caption="`${room.title}, ${subtestLabel[active.subtest]}`"
            :questions="room.questions"
            :drafts="drafts"
            :locked="locked"
            @answer="exam.setAnswer"
            @flag="exam.toggleFlag"
        >
            <template #notice>
                <p v-if="saveState === 'offline'" role="alert" class="rounded-lg bg-red-50 px-4 py-3 text-red-600">
                    Koneksi terputus. Jawaban dikunci sementara dan akan dikirim ulang otomatis. Jangan tutup halaman
                    ini.
                </p>
                <ProblemList :problems="problems" />
            </template>
        </QuestionWorkspace>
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
