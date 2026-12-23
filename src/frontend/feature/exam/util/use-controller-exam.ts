import { router } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, reactive, ref, shallowRef } from 'vue';
import { fetchRoom, finishSection, openSection, saveAnswers, takeOver } from '@/repository/exam/action';
import type { Answer, AnswerDraft, Room } from '@/repository/exam/dto';

const SAVE_DELAY = 500;
const RETRY_DELAY = 3000;

export function useControllerExam(initial: Room) {
    const room = shallowRef(initial);
    const drafts = reactive(new Map<number, AnswerDraft>());
    const index = ref(0);
    const saveState = ref<'saved' | 'saving' | 'offline'>('saved');
    const problems = ref<string[]>([]);
    const busy = ref(false);

    // Waktu mengikuti jam server, jadi jam perangkat yang salah tidak berpengaruh.
    let offset = 0;
    const now = ref(initial.now);
    const dirty = new Set<number>();
    let flushing: Promise<void> | null = null;
    let saveTimer = 0;
    let clock = 0;
    let refreshing = false;
    let nextRefresh = 0;

    const active = computed(() => room.value.sections.find((section) => section.status === 'active') ?? null);
    const waiting = computed(() => Math.max(0, (active.value?.starts_at ?? 0) - now.value));
    const remaining = computed(() => Math.max(0, (active.value?.deadline_at ?? 0) - now.value));
    const running = computed(() => Boolean(active.value) && waiting.value === 0 && room.value.questions.length > 0);
    const question = computed(() => room.value.questions.at(index.value) ?? null);
    const draft = computed(() => (question.value ? drafts.get(question.value.id) : undefined));
    const locked = computed(() => saveState.value === 'offline' || remaining.value === 0 || !room.value.owned);
    const summary = computed(() => {
        const list = room.value.questions.map((item) => drafts.get(item.id));
        const answered = list.filter((item) => item && item.answer !== null).length;
        return { answered, blank: list.length - answered, flagged: list.filter((item) => item?.flagged).length };
    });

    function apply(next: Room) {
        const changedSection = next.questions[0]?.id !== room.value.questions[0]?.id;
        room.value = next;
        offset = next.now - Date.now() / 1000;
        tick();
        if (changedSection) {
            index.value = 0;
            drafts.clear();
            dirty.clear();
        }
        for (const answer of next.answers) {
            // Ketikan yang belum tersimpan lebih baru daripada data server.
            if (!dirty.has(answer.question_id)) {
                drafts.set(answer.question_id, { ...answer });
            }
        }
    }

    async function refresh() {
        if (refreshing) {
            return;
        }
        refreshing = true;
        const next = await fetchRoom(room.value.id);
        refreshing = false;
        if (!next) {
            nextRefresh = Date.now() + RETRY_DELAY;
            return;
        }
        if (next.finished) {
            router.visit(`/results/${next.id}`, { replace: true });
            return;
        }
        nextRefresh = Date.now() + 1500;
        apply(next);
    }

    async function send() {
        while (dirty.size) {
            const batch = [...dirty].map((id) => ({ ...drafts.get(id)! }));
            saveState.value = saveState.value === 'offline' ? 'offline' : 'saving';
            const result = await saveAnswers(room.value.id, batch);
            if (!result.ok) {
                if (result.retry) {
                    saveState.value = 'offline';
                    window.clearTimeout(saveTimer);
                    saveTimer = window.setTimeout(() => void flush(), RETRY_DELAY);
                    return;
                }
                dirty.clear();
                saveState.value = 'saved';
                problems.value = result.problems;
                await refresh();
                return;
            }
            for (const sent of batch) {
                if (drafts.get(sent.question_id)?.revision === sent.revision) {
                    dirty.delete(sent.question_id);
                }
            }
        }
        saveState.value = 'saved';
    }

    function flush(): Promise<void> {
        window.clearTimeout(saveTimer);
        flushing ??= send().finally(() => (flushing = null));
        return flushing;
    }

    function change(patch: Partial<Pick<AnswerDraft, 'answer' | 'flagged'>>) {
        if (!question.value || locked.value) {
            return;
        }
        const id = question.value.id;
        const current = drafts.get(id) ?? { question_id: id, answer: null, flagged: false, revision: 0 };
        drafts.set(id, { ...current, ...patch, revision: current.revision + 1 });
        dirty.add(id);
        problems.value = [];
        saveState.value = 'saving';
        window.clearTimeout(saveTimer);
        saveTimer = window.setTimeout(() => void flush(), SAVE_DELAY);
    }

    async function act(run: () => ReturnType<typeof takeOver>) {
        busy.value = true;
        const result = await run();
        problems.value = result.problems;
        await refresh();
        busy.value = false;
        return result;
    }

    const open = (section: number) => act(() => openSection(room.value.id, section));
    const claimDevice = () => act(() => takeOver(room.value.id));

    async function finish() {
        const section = active.value;
        if (!section) {
            return { ok: true, problems: [] };
        }
        await flush();
        if (dirty.size) {
            return {
                ok: false,
                problems: ['Jawaban terakhir belum tersimpan. Tunggu koneksi kembali lalu coba lagi.'],
            };
        }
        return act(() => finishSection(room.value.id, section.id));
    }

    function tick() {
        now.value = Math.floor(Date.now() / 1000 + offset);
        const section = active.value;
        if (!section || Date.now() < nextRefresh) {
            return;
        }
        const started = waiting.value === 0 && room.value.questions.length === 0;
        const ended = waiting.value === 0 && remaining.value === 0;
        if (ended && dirty.size && !flushing) {
            void flush().then(refresh);
        } else if (started || ended) {
            void refresh();
        }
    }

    const onVisible = () => document.visibilityState === 'visible' && void refresh();
    const onOnline = () => void flush();
    function onLeave(event: BeforeUnloadEvent) {
        if (dirty.size) {
            event.preventDefault();
        }
    }

    onMounted(() => {
        apply(initial);
        clock = window.setInterval(tick, 500);
        document.addEventListener('visibilitychange', onVisible);
        window.addEventListener('online', onOnline);
        window.addEventListener('beforeunload', onLeave);
    });
    onBeforeUnmount(() => {
        window.clearInterval(clock);
        window.clearTimeout(saveTimer);
        document.removeEventListener('visibilitychange', onVisible);
        window.removeEventListener('online', onOnline);
        window.removeEventListener('beforeunload', onLeave);
    });

    return {
        room,
        drafts,
        index,
        question,
        draft,
        active,
        waiting,
        remaining,
        running,
        locked,
        saveState,
        summary,
        problems,
        busy,
        setAnswer: (answer: Answer) => change({ answer }),
        toggleFlag: () => change({ flagged: !draft.value?.flagged }),
        open,
        finish,
        claimDevice,
    };
}
