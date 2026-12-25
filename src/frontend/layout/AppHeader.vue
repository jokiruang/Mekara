<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import PopMenu from '@/components/ui/PopMenu.vue';
import { inisial } from '@/lib/format';
import LogoutDialog from '@/shared/component/LogoutDialog.vue';

defineProps<{ section: string; title: string; collapsed: boolean }>();
const emit = defineEmits<{ menu: []; toggle: [] }>();

const leaving = ref(false);
const user = computed(() => usePage().props.auth.user);
const roleName = computed(() => (user.value?.role === 'SuperAdmin' ? 'Super Admin' : 'Admin'));
</script>

<template>
    <header
        class="sticky top-0 z-20 flex h-16 items-center justify-between gap-4 border-b border-gray-100 bg-white px-4 lg:static lg:h-20 lg:px-8"
    >
        <div class="flex min-w-0 items-center gap-3 font-medium">
            <button type="button" aria-label="Buka menu" class="icon-trigger flex lg:hidden" @click="emit('menu')">
                <AppIcon name="menu" :size="24" />
            </button>
            <button
                type="button"
                :aria-label="collapsed ? 'Lebarkan sidebar' : 'Ciutkan sidebar'"
                :aria-expanded="!collapsed"
                title="Ctrl+B"
                class="icon-trigger hidden lg:flex"
                @click="emit('toggle')"
            >
                <AppIcon name="sidebar" />
            </button>
            <span class="hidden text-gray-400 sm:inline">{{ section }}</span>
            <AppIcon name="chevron-right" class="hidden! text-blue-600 sm:inline-block!" />
            <span class="truncate text-blue-600">{{ title }}</span>
        </div>
        <PopMenu v-if="user" label="Akun" panel-class="right-0 top-full mt-2">
            <template #trigger="{ open }">
                <span class="flex items-center gap-2 sm:gap-6">
                    <span class="flex items-center gap-2 text-left">
                        <span
                            class="flex size-10 items-center justify-center rounded-full bg-blue-50 font-semibold text-blue-600"
                        >
                            {{ inisial(user.name) }}
                        </span>
                        <span class="hidden font-medium sm:block">
                            <span class="block max-w-40 truncate">{{ user.name }}</span>
                            <span class="block text-xs text-gray-600">{{ roleName }}</span>
                        </span>
                    </span>
                    <AppIcon
                        name="chevron-right"
                        class="transition-transform duration-200"
                        :class="{ 'rotate-90': open }"
                    />
                </span>
            </template>
            <div class="w-52 rounded-lg border border-gray-100 bg-white p-1 shadow-lg">
                <p class="border-b border-gray-50 px-3 py-2 sm:hidden">
                    <span class="block truncate font-medium">{{ user.name }}</span>
                    <span class="block text-xs text-gray-600">{{ roleName }}</span>
                </p>
                <button
                    type="button"
                    class="flex w-full items-center gap-2 rounded-md px-3 py-2 font-medium text-red-500 transition-colors duration-200 hover:bg-gray-50 pointer-coarse:py-3"
                    @click="leaving = true"
                >
                    <AppIcon name="logout" :size="16" />
                    Keluar
                </button>
            </div>
        </PopMenu>
        <LogoutDialog v-if="leaving" href="/admin/logout" @close="leaving = false" />
    </header>
</template>
