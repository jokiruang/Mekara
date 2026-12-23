<script setup lang="ts">
import { ref } from 'vue';
import whatsapp from '@/assets/landing/whatsapp.svg';
import AppIcon from '@/components/ui/AppIcon.vue';
import { useWhatsapp } from '@/hooks/use-whatsapp';
import { faqs } from '../data';

const chat = useWhatsapp();
const opened = ref(0);
</script>

<template>
    <div class="flex w-full max-w-[660px] flex-col gap-3">
        <section v-for="(faq, index) in faqs" :key="faq.question" class="neo-card px-5 py-4">
            <h3>
                <button
                    type="button"
                    :aria-expanded="opened === index"
                    :aria-controls="`faq-${index}`"
                    class="flex w-full items-center justify-between gap-4 text-left text-base font-medium"
                    @click="opened = opened === index ? -1 : index"
                >
                    {{ faq.question }}
                    <span
                        class="grid rounded-md border-r-2 border-b-2 border-gray-800 bg-yellow-200 p-1 transition-transform duration-300 *:col-start-1 *:row-start-1 *:transition-opacity *:duration-300"
                        :class="{ 'rotate-180': opened === index }"
                    >
                        <AppIcon name="add" :class="{ 'opacity-0': opened === index }" />
                        <AppIcon name="minus" :class="{ 'opacity-0': opened !== index }" />
                    </span>
                </button>
            </h3>
            <div :id="`faq-${index}`" class="collapse-panel" :data-open="opened === index">
                <div><p class="mt-3 border-t border-gray-100 pt-3 text-gray-600">{{ faq.answer }}</p></div>
            </div>
        </section>
        <a
            :href="chat"
            class="flex items-center justify-center gap-3 rounded-xl border border-r-[3px] border-b-[3px] border-gray-800 bg-blue-600 px-5 py-4 text-center text-base font-semibold text-white hover:bg-blue-700"
        >
            Masih ada yang dibingungkan? Hubungi CS Mekara
            <img :src="whatsapp" alt="" width="24" height="24" />
        </a>
    </div>
</template>
