import { router } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { deleteQuestions, fetchQuestion, markReady, saveQuestion, uploadImage } from '@/repository/content/action';
import type { EditorContent, Question } from '@/repository/content/dto';
import { emptyQuestion } from '../data';

const AUTOSAVE_DELAY = 2000;

export function useControllerQuestion(content: EditorContent) {
    const sections = ref(content.sections);
    const sectionIndex = ref(0);
    const questionId = ref<number | null>(null);
    const question = ref<Question>(emptyQuestion());
    const saved = ref(JSON.stringify(question.value));
    const problems = ref<string[]>([]);
    const saving = ref(false);
    const uploading = ref(false);
    const loading = ref(false);

    const section = computed(() => sections.value[sectionIndex.value]);
    const withDomain = computed(() => section.value.subtest === 'lip');
    const dirty = computed(() => JSON.stringify(question.value) !== saved.value);
    const position = computed(() => section.value.questions.findIndex((slot) => slot.id === questionId.value));

    let timer: ReturnType<typeof setTimeout> | undefined;
    let inFlight: Promise<boolean> | null = null;

    function show(value: Question, id: number | null) {
        questionId.value = id;
        question.value = value;
        saved.value = JSON.stringify(value);
    }

    async function write(): Promise<boolean> {
        saving.value = true;
        const target = section.value;
        const domain = question.value.domain;
        const snapshot = JSON.stringify(question.value);
        const result = await saveQuestion(content.id, target.id, questionId.value, question.value);
        saving.value = false;
        problems.value = result.problems;
        if (!result.ok || !result.id) {
            return false;
        }
        const complete = result.data?.complete ?? false;
        const slot = target.questions.find((item) => item.id === result.id);
        if (slot) {
            slot.complete = complete;
            slot.domain = domain;
        } else {
            target.questions.push({ id: result.id, complete, domain });
            questionId.value = result.id;
        }
        saved.value = snapshot;
        return true;
    }

    /** Simpanan dijalankan bergantian supaya soal baru tidak tersimpan dua kali. */
    async function save(): Promise<boolean> {
        clearTimeout(timer);
        if (inFlight) {
            await inFlight;
        }
        if (!dirty.value) {
            return true;
        }
        inFlight = write();
        const ok = await inFlight;
        inFlight = null;
        return ok;
    }

    async function open(id: number | null) {
        if (!(await save())) {
            return;
        }
        if (id === null) {
            show(emptyQuestion(), null);
            return;
        }
        loading.value = true;
        const data = await fetchQuestion(content.id, id);
        loading.value = false;
        if (data) {
            show(data, id);
        } else {
            problems.value = ['Soal gagal dimuat. Coba lagi.'];
        }
    }

    /** Soal berikutnya, atau soal baru bila yang dibuka sudah yang terakhir. */
    async function next() {
        if (await save()) {
            const index = position.value;
            await open(index < 0 ? null : (section.value.questions[index + 1]?.id ?? null));
        }
    }

    async function openSection(index: number) {
        if (!(await save())) {
            return;
        }
        sectionIndex.value = index;
        show(emptyQuestion(), null);
        await open(section.value.questions[0]?.id ?? null);
    }

    async function remove() {
        clearTimeout(timer);
        const id = questionId.value;
        if (id !== null) {
            const result = await deleteQuestions(content.id, [id]);
            problems.value = result.problems;
            if (!result.ok) {
                return;
            }
            section.value.questions = section.value.questions.filter((slot) => slot.id !== id);
        }
        show(emptyQuestion(), null);
        await open(section.value.questions[0]?.id ?? null);
    }

    async function attach(file: File) {
        uploading.value = true;
        const result = await uploadImage(file);
        uploading.value = false;
        problems.value = result.problems;
        if (result.data) {
            question.value.image_path = result.data.path;
            question.value.image_url = result.data.url;
        }
    }

    async function publish() {
        if (!(await save())) {
            return;
        }
        const result = await markReady(content.id);
        problems.value = result.problems;
        if (result.ok) {
            router.visit('/admin/contents');
        }
    }

    watch(
        question,
        () => {
            clearTimeout(timer);
            // Server menolak soal LIP tanpa domain, jadi simpan otomatis menunggu domainnya dipilih.
            const ready = question.value.body.trim() && (!withDomain.value || question.value.domain);
            if (dirty.value && ready) {
                timer = setTimeout(() => void save(), AUTOSAVE_DELAY);
            }
        },
        { deep: true },
    );

    function warn(event: BeforeUnloadEvent) {
        if (dirty.value) {
            event.preventDefault();
        }
    }

    onMounted(() => {
        window.addEventListener('beforeunload', warn);
        void open(section.value.questions[0]?.id ?? null);
    });
    onBeforeUnmount(() => {
        clearTimeout(timer);
        window.removeEventListener('beforeunload', warn);
    });

    return {
        sections,
        section,
        sectionIndex,
        question,
        questionId,
        position,
        problems,
        saving,
        uploading,
        loading,
        dirty,
        save,
        open,
        next,
        openSection,
        withDomain,
        remove,
        attach,
        publish,
    };
}
