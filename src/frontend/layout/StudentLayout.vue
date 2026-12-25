<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed, useTemplateRef } from 'vue';
import flower from '@/assets/landing/flower-pale.svg';
import google from '@/assets/landing/google.svg';
import AppIcon from '@/components/ui/AppIcon.vue';
import NeoButton from '@/components/ui/NeoButton.vue';
import PopMenu from '@/components/ui/PopMenu.vue';
import LoginPopup from '@/feature/auth/component/LoginPopup.vue';
import ContactPopup from '@/feature/info/component/ContactPopup.vue';
import { type PopupName, usePopup } from '@/hooks/use-popup';
import BrandLogo from '@/shared/component/BrandLogo.vue';
import LogoutDialog from '@/shared/component/LogoutDialog.vue';
import SiteFooter from './SiteFooter.vue';
import { publicMenu, seriesName, seriesOrder, studentMenu } from './studentData';

withDefaults(
    defineProps<{
        footer?: 'full' | 'bar';
        flowers?: boolean;
        /** Tanpa header dan menu, untuk halaman status. */
        bare?: boolean;
        /** Tautan footer yang tetap bisa dibuka. Kosongkan bila semua bisa. */
        openLinks?: string[];
    }>(),
    { footer: 'bar', openLinks: undefined },
);

const page = usePage();
const user = computed(() => page.props.auth.user);
const isStudent = computed(() => user.value?.role === 'user');
const drawer = useTemplateRef<HTMLDialogElement>('drawer');
const close = () => drawer.value?.close();
const popup = usePopup();
const shown = popup.active;
popup.openFrom(page.url);

function openFromDrawer(name: PopupName) {
    close();
    popup.open(name);
}
const isActive = (href: string) => page.url.split(/[?#]/)[0].startsWith(href);
</script>

<template>
    <div class="relative flex min-h-dvh flex-col overflow-x-clip bg-white font-outfit">
        <header v-if="!bare" class="relative z-20 border-b-2 border-gray-100 bg-white print:hidden">
            <div class="page flex h-[72px] items-center justify-between gap-4">
                <div class="flex items-center gap-12">
                    <Link :href="isStudent ? '/my-tryouts' : '/'" aria-label="Beranda Mekara"><BrandLogo /></Link>
                    <nav aria-label="Menu utama" class="hidden items-center gap-8 font-semibold lg:flex">
                        <PopMenu panel-class="top-9 left-0">
                            <template #trigger="{ open }">
                                <span class="flex items-center gap-2 transition-colors duration-200 hover:text-blue-600"
                                    >Paket Belajar
                                    <AppIcon
                                        name="chevron-down"
                                        class="transition-transform duration-200"
                                        :class="{ 'rotate-180': open }"
                                /></span>
                            </template>
                            <div class="neo-card flex w-52 flex-col p-2 font-medium">
                                <Link href="/catalog" class="rounded-md px-3 py-2 hover:bg-blue-50">Semua Paket</Link>
                                <Link
                                    v-for="series in seriesOrder"
                                    :key="series"
                                    :href="`/catalog?seri=${series}`"
                                    class="rounded-md px-3 py-2 hover:bg-blue-50"
                                    >{{ seriesName(series) }}</Link
                                >
                            </div>
                        </PopMenu>
                        <a v-for="item in publicMenu" :key="item.href" :href="item.href" class="hover:text-blue-600">{{
                            item.label
                        }}</a>
                        <button type="button" class="hover:text-blue-600" @click="popup.open('hubungi')">
                            Hubungi Kami
                        </button>
                    </nav>
                </div>
                <div class="flex items-center gap-3">
                    <Link
                        v-if="isStudent"
                        href="/profile"
                        class="hidden px-3 py-2 font-semibold hover:text-blue-600 sm:block"
                        >Profil</Link
                    >
                    <NeoButton v-else-if="user" href="/admin" class="min-h-[37px]! py-2!">Panel</NeoButton>
                    <template v-else>
                        <button
                            type="button"
                            class="hidden items-center gap-2 px-6 py-2 font-semibold hover:text-blue-600 sm:flex"
                            @click="popup.open('masuk')"
                        >
                            <img :src="google" alt="" width="24" height="24" class="size-5" />Masuk
                        </button>
                        <NeoButton class="min-h-[37px]! px-4! py-2!" @click="popup.open('masuk')"
                            ><img
                                :src="google"
                                alt=""
                                width="24"
                                height="24"
                                class="size-5 rounded-full bg-white p-0.5"
                            />Daftar</NeoButton
                        >
                    </template>
                    <button
                        type="button"
                        aria-label="Buka menu"
                        class="flex h-[37px] items-center justify-center rounded-lg border-r-2 border-b-2 border-blue-900 bg-blue-600 px-4 text-white hover:bg-blue-700"
                        :class="isStudent ? 'sm:w-[100px]' : 'lg:hidden'"
                        @click="drawer?.showModal()"
                    >
                        <AppIcon name="menu" />
                    </button>
                </div>
            </div>
        </header>

        <dialog
            v-if="!bare"
            ref="drawer"
            aria-label="Menu"
            class="drawer drawer-right w-[280px] bg-white px-4 py-6 font-outfit"
            @click.self="close"
        >
            <div class="mb-4 flex items-center justify-between">
                <BrandLogo />
                <button type="button" aria-label="Tutup menu" class="p-2" @click="close">
                    <AppIcon name="close" />
                </button>
            </div>
            <nav v-if="isStudent" aria-label="Menu akun" class="flex flex-col gap-1 font-medium text-gray-600">
                <Link
                    v-for="item in studentMenu"
                    :key="item.href"
                    :href="item.href"
                    :aria-current="isActive(item.href) ? 'page' : undefined"
                    class="flex items-center gap-3 rounded-lg p-3"
                    :class="
                        isActive(item.href)
                            ? 'border-r-2 border-b-2 border-gray-800 bg-blue-600 text-white'
                            : 'hover:bg-gray-50'
                    "
                    @click="close"
                    ><AppIcon :name="item.icon" />{{ item.label }}</Link
                >
                <button
                    type="button"
                    class="flex items-center gap-3 rounded-lg p-3 text-left hover:bg-gray-50"
                    @click="openFromDrawer('bantuan')"
                >
                    <AppIcon name="support" />Pusat Bantuan
                </button>
            </nav>
            <nav
                aria-label="Menu situs"
                class="flex flex-col gap-1 font-medium text-gray-600"
                :class="{ 'mt-3 border-t border-gray-100 pt-3 lg:hidden': isStudent }"
            >
                <Link href="/catalog" class="rounded-lg p-3 hover:bg-gray-50" @click="close">Paket Belajar</Link>
                <a
                    v-for="item in publicMenu"
                    :key="item.href"
                    :href="item.href"
                    class="rounded-lg p-3 hover:bg-gray-50"
                    @click="close"
                    >{{ item.label }}</a
                >
                <button
                    type="button"
                    class="rounded-lg p-3 text-left hover:bg-gray-50"
                    @click="openFromDrawer('hubungi')"
                >
                    Hubungi Kami
                </button>
            </nav>
            <button
                v-if="isStudent"
                type="button"
                class="mt-1 flex w-full items-center gap-3 rounded-lg p-3 font-medium text-red-500 hover:bg-red-50"
                @click="openFromDrawer('keluar')"
            >
                <AppIcon name="logout" />Keluar
            </button>
        </dialog>

        <template v-if="flowers">
            <img
                :src="flower"
                alt=""
                class="pointer-events-none absolute -left-[237px] hidden max-w-none sm:block print:hidden"
                :class="bare ? '-top-[256px]' : '-top-[184px]'"
            />
            <img
                :src="flower"
                alt=""
                class="pointer-events-none absolute -right-[296px] bottom-0 hidden max-w-none sm:block print:hidden"
            />
        </template>
        <main class="relative flex-1"><slot /></main>
        <SiteFooter :bar-only="footer === 'bar'" :open-links="openLinks" class="relative print:hidden" />

        <LoginPopup v-if="shown === 'masuk' && !user" @close="popup.close" />
        <ContactPopup
            v-else-if="shown === 'hubungi' || shown === 'bantuan'"
            :help="shown === 'bantuan'"
            @close="popup.close"
        />
        <LogoutDialog v-else-if="shown === 'keluar' && isStudent" href="/logout" @close="popup.close" />
    </div>
</template>
