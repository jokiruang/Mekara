<script setup lang="ts" generic="T extends { id: number }">
import type { Column, Paged } from '@/types';
import { useNavigating } from '@/hooks/use-navigating';
import RePagination from './RePagination.vue';

const props = defineProps<{ columns: Column[]; rows: Paged<T>; empty: string; selectable?: boolean }>();
const emit = defineEmits<{ page: [page: number] }>();
const selected = defineModel<number[]>('selected', { default: () => [] });

defineSlots<{
    toolbar?(): unknown;
    cell(slot: { row: T; column: string; index: number }): unknown;
    actions?(slot: { row: T; index: number }): unknown;
}>();

function toggleAll(event: Event) {
    selected.value = (event.target as HTMLInputElement).checked ? props.rows.items.map((row) => row.id) : [];
}

const navigating = useNavigating();
const alignment = { left: 'text-left', center: 'text-center' };
</script>

<template>
    <section class="card">
        <div
            v-if="$slots.toolbar"
            class="mb-4 grid grid-cols-2 items-center gap-3 sm:flex sm:flex-wrap md:mb-6 md:gap-4"
        >
            <slot name="toolbar" />
        </div>
        <div class="[container:table/inline-size]">
            <label v-if="selectable && rows.items.length" class="table-select-all mb-3 items-center gap-3 font-medium">
                <input
                    type="checkbox"
                    class="size-4"
                    :checked="selected.length === rows.items.length"
                    @change="toggleAll"
                />
                Pilih semua di halaman ini
            </label>
            <div class="relative overflow-x-auto" :aria-busy="navigating">
                <Transition name="fade"
                    ><span v-if="navigating" class="absolute inset-x-0 top-24 z-10 flex justify-center text-blue-600"
                        ><span class="spinner size-7" /></span
                ></Transition>
                <table
                    class="table-cards w-full border-collapse transition-opacity duration-300"
                    :class="{ 'pointer-events-none opacity-40': navigating }"
                >
                    <thead>
                        <tr class="border-y border-gray-100 bg-gray-50 text-xs">
                            <th v-if="selectable" class="w-10 pl-4 text-left">
                                <input
                                    type="checkbox"
                                    aria-label="Pilih semua di halaman ini"
                                    class="size-4 align-middle accent-blue-600"
                                    :checked="rows.items.length > 0 && selected.length === rows.items.length"
                                    @change="toggleAll"
                                />
                            </th>
                            <th
                                v-for="column in columns"
                                :key="column.key"
                                scope="col"
                                class="px-4 py-3 font-semibold whitespace-nowrap"
                                :class="alignment[column.align ?? 'left']"
                            >
                                {{ column.label }}
                            </th>
                            <th v-if="$slots.actions" scope="col" class="w-[60px] px-1 py-3 text-center font-semibold">
                                Aksi
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr
                            v-for="(row, index) in rows.items"
                            :key="row.id"
                            class="border-b border-gray-100 font-medium text-gray-600 transition-colors duration-200 hover:bg-gray-50/60"
                            :class="{ 'bg-blue-50': selectable && selected.includes(row.id) }"
                        >
                            <td v-if="selectable" class="cell-select pl-4">
                                <input
                                    v-model="selected"
                                    type="checkbox"
                                    :value="row.id"
                                    aria-label="Pilih baris"
                                    class="size-4 align-middle accent-blue-600"
                                />
                            </td>
                            <td
                                v-for="column in columns"
                                :key="column.key"
                                :data-label="column.label"
                                class="px-4 py-[18px]"
                                :class="alignment[column.align ?? 'left']"
                            >
                                <div class="min-w-0">
                                    <slot name="cell" :row="row" :column="column.key" :index="index" />
                                </div>
                            </td>
                            <td v-if="$slots.actions" class="cell-actions px-1 text-center">
                                <slot name="actions" :row="row" :index="index" />
                            </td>
                        </tr>
                        <tr v-if="rows.items.length === 0" class="row-empty">
                            <td :colspan="columns.length + 2" class="px-4 py-14 text-center text-gray-400">
                                {{ empty }}
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </div>
        <RePagination :page="rows.page" :per-page="rows.per_page" :total="rows.total" @page="emit('page', $event)" />
    </section>
</template>
