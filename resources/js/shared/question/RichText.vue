<script setup lang="ts">
import { computed } from 'vue';
import { parseBlocks } from '@/lib/rich-text';
import InlineText from './InlineText.vue';

const props = defineProps<{ text: string }>();
const blocks = computed(() => parseBlocks(props.text));
</script>

<template>
    <div class="flex flex-col gap-3">
        <template v-for="(block, index) in blocks" :key="index">
            <p v-if="block.kind === 'text'" class="break-words whitespace-pre-line">
                <InlineText :parts="block.parts" />
            </p>
            <div v-else class="overflow-x-auto">
                <table class="border-collapse">
                    <tr v-for="(row, line) in block.rows" :key="line">
                        <component
                            :is="line ? 'td' : 'th'"
                            v-for="(cell, column) in row"
                            :key="column"
                            class="border border-gray-200 px-3 py-2 text-left"
                            ><InlineText :parts="cell"
                        /></component>
                    </tr>
                </table>
            </div>
        </template>
    </div>
</template>
