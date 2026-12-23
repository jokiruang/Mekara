import { onBeforeUnmount, onMounted, ref, watch } from 'vue';

const STORAGE_KEY = 'mekara:sidebar';

interface Saved {
    collapsed: boolean;
    closed: string[];
}

function read(): Saved {
    try {
        return { collapsed: false, closed: [], ...JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '{}') };
    } catch {
        return { collapsed: false, closed: [] };
    }
}

// Di luar komponen karena layout dipasang ulang setiap pindah halaman.
const saved = read();
const collapsed = ref(saved.collapsed);
const closedSections = ref(saved.closed);
watch([collapsed, closedSections], () => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify({ collapsed: collapsed.value, closed: closedSections.value }));
});

const toggle = () => (collapsed.value = !collapsed.value);

function toggleSection(title: string) {
    closedSections.value = closedSections.value.includes(title)
        ? closedSections.value.filter((item) => item !== title)
        : [...closedSections.value, title];
}

export function useSidebar() {
    return { collapsed, closedSections, toggle, toggleSection };
}

/** Ctrl+B atau Cmd+B, sama seperti sidebar shadcn. */
export function useSidebarShortcut(run: () => void) {
    function onKey(event: KeyboardEvent) {
        if (event.key.toLowerCase() === 'b' && (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey) {
            event.preventDefault();
            run();
        }
    }
    onMounted(() => window.addEventListener('keydown', onKey));
    onBeforeUnmount(() => window.removeEventListener('keydown', onKey));
}
