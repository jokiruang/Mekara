<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { useTemplateRef } from 'vue';
import { useSidebar, useSidebarShortcut } from '@/hooks/use-sidebar';
import AppHeader from './AppHeader.vue';
import AppSidebar from './AppSidebar.vue';

defineProps<{ section: string; title: string }>();

const { collapsed, toggle } = useSidebar();
const drawer = useTemplateRef<HTMLDialogElement>('drawer');
const isDesktop = () => window.matchMedia('(min-width: 1024px)').matches;

useSidebarShortcut(() => {
    if (isDesktop()) {
        toggle();
    } else if (drawer.value?.open) {
        drawer.value.close();
    } else {
        drawer.value?.showModal();
    }
});
</script>

<template>
    <Head :title="title" />
    <div
        class="min-h-dvh transition-[padding] duration-200 ease-linear"
        :class="collapsed ? 'lg:pl-[76px]' : 'lg:pl-[236px]'"
    >
        <aside
            class="fixed inset-y-0 left-0 z-30 hidden border-r border-gray-100 bg-white transition-[width] duration-200 ease-linear lg:block"
            :class="collapsed ? 'w-[76px]' : 'w-[236px]'"
        >
            <AppSidebar :collapsed="collapsed" />
            <button
                type="button"
                tabindex="-1"
                aria-hidden="true"
                class="absolute inset-y-0 -right-2 w-4 transition-colors after:absolute after:inset-y-0 after:left-1/2 after:w-0.5 after:transition-colors hover:after:bg-blue-300"
                :class="collapsed ? 'cursor-e-resize!' : 'cursor-w-resize!'"
                @click="toggle"
            />
        </aside>
        <dialog
            ref="drawer"
            aria-label="Menu"
            class="drawer drawer-left w-[272px] bg-white lg:hidden"
            @click.self="drawer?.close()"
        >
            <AppSidebar @navigate="drawer?.close()" />
        </dialog>
        <AppHeader
            :section="section"
            :title="title"
            :collapsed="collapsed"
            @menu="drawer?.showModal()"
            @toggle="toggle"
        />
        <main class="px-4 py-6 lg:px-8 lg:py-8"><slot /></main>
    </div>
</template>
