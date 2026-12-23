<script lang="ts">
// Layout dipasang ulang tiap pindah halaman, jadi posisi gulir disimpan di luar komponen.
let scrollTop = 0;
</script>

<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed, onMounted, ref, useTemplateRef } from 'vue';
import logo from '@/assets/brand/logo.svg';
import AppIcon from '@/components/ui/AppIcon.vue';
import { useSidebar } from '@/hooks/use-sidebar';
import { adminSections, isActive, superadminSections } from './sidebarData';

const props = defineProps<{ collapsed?: boolean }>();
const emit = defineEmits<{ navigate: [] }>();
const page = usePage();
const { closedSections, toggleSection } = useSidebar();
const isSuperadmin = computed(() => page.props.auth.user?.role === 'SuperAdmin');
const sections = computed(() => (isSuperadmin.value ? superadminSections : adminSections));
const isOpen = (title: string) => props.collapsed || !closedSections.value.includes(title);

const tip = ref<{ label: string; top: string } | null>(null);
function showTip(label: string, event: Event) {
    const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
    tip.value = props.collapsed ? { label, top: `${box.top + box.height / 2}px` } : null;
}

const scroller = useTemplateRef<HTMLDivElement>('scroller');
onMounted(() => scroller.value?.scrollTo({ top: scrollTop }));
function onScroll() {
    scrollTop = scroller.value?.scrollTop ?? 0;
    tip.value = null;
}
</script>

<template>
    <div
        ref="scroller"
        class="flex h-full flex-col gap-5 overflow-x-hidden overflow-y-auto px-4 py-6 [scrollbar-width:thin] lg:py-8"
        :class="{ '[scrollbar-width:none]!': collapsed }"
        @scroll.passive="onScroll"
    >
        <div class="flex items-center gap-2">
            <img :src="logo" alt="" width="40" height="40" class="shrink-0" />
            <div class="whitespace-nowrap transition-opacity duration-200" :class="{ 'opacity-0': collapsed }">
                <p class="text-base font-bold text-blue-600">Mekara</p>
                <p class="-mt-0.5 text-xs font-medium text-gray-600">
                    {{ isSuperadmin ? 'Super Admin Workspace' : 'Admin Workspace' }}
                </p>
            </div>
        </div>
        <nav aria-label="Menu utama" class="flex flex-col gap-5">
            <div v-for="section in sections" :key="section.title" class="flex flex-col border-t border-gray-100 pt-5">
                <button
                    type="button"
                    :aria-expanded="isOpen(section.title)"
                    :tabindex="collapsed ? -1 : undefined"
                    class="flex items-center justify-between overflow-hidden rounded-md px-3 text-left text-xs font-semibold tracking-widest whitespace-nowrap text-gray-400 transition-[height,margin,opacity,color] duration-200 ease-linear hover:text-gray-600"
                    :class="collapsed ? 'mb-0 h-0 opacity-0' : 'mb-2 h-7'"
                    @click="toggleSection(section.title)"
                >
                    {{ section.title }}
                    <AppIcon
                        name="chevron-right"
                        :size="14"
                        class="transition-transform duration-200"
                        :class="{ 'rotate-90': isOpen(section.title) }"
                    />
                </button>
                <div class="collapse-panel" :data-open="isOpen(section.title)">
                    <div class="flex flex-col gap-1">
                        <Link
                            v-for="item in section.items"
                            :key="item.href"
                            :href="item.href"
                            :aria-label="item.label"
                            :aria-current="isActive(item.href, page.url) ? 'page' : undefined"
                            class="relative flex items-center gap-3 overflow-hidden rounded-lg p-3 font-medium whitespace-nowrap transition-colors duration-200"
                            :class="
                                isActive(item.href, page.url)
                                    ? 'bg-blue-600 text-white'
                                    : 'text-gray-600 hover:bg-gray-50'
                            "
                            @click="emit('navigate')"
                            @mouseenter="showTip(item.label, $event)"
                            @focus="showTip(item.label, $event)"
                            @mouseleave="tip = null"
                            @blur="tip = null"
                        >
                            <AppIcon :name="item.icon" />
                            <span class="flex-1 transition-opacity duration-200" :class="{ 'opacity-0': collapsed }">{{
                                item.label
                            }}</span>
                            <template v-if="item.badge && page.props[item.badge] > 0">
                                <span
                                    class="rounded px-2 transition-opacity duration-200"
                                    :class="[
                                        isActive(item.href, page.url)
                                            ? 'bg-white text-blue-600'
                                            : 'bg-gray-50 text-gray-600',
                                        { 'opacity-0': collapsed },
                                    ]"
                                    >{{ page.props[item.badge] }}</span
                                >
                                <span
                                    class="absolute top-2 left-7 size-2 rounded-full bg-red-500 transition-transform duration-200"
                                    :class="{ 'scale-0': !collapsed }"
                                />
                            </template>
                        </Link>
                    </div>
                </div>
            </div>
        </nav>
        <Teleport to="body">
            <Transition name="tip">
                <span
                    v-if="tip && collapsed"
                    role="tooltip"
                    class="pointer-events-none fixed left-[84px] z-40 -translate-y-1/2 rounded-md bg-gray-800 px-3 py-1.5 text-xs font-medium whitespace-nowrap text-white"
                    :style="{ top: tip.top }"
                    >{{ tip.label }}</span
                >
            </Transition>
        </Teleport>
    </div>
</template>
