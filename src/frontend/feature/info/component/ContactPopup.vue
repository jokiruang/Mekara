<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import instagram from '@/assets/landing/instagram-color.svg';
import whatsapp from '@/assets/landing/whatsapp.svg';
import { useWhatsapp } from '@/hooks/use-whatsapp';
import BrandPopup from '@/shared/component/BrandPopup.vue';
import ContactRow from './ContactRow.vue';

defineProps<{ help?: boolean }>();
const emit = defineEmits<{ close: [] }>();
const page = usePage();
const chat = useWhatsapp();
</script>

<template>
    <BrandPopup
        :title="help ? 'Pusat Bantuan' : 'Hubungi Kami!'"
        :text="
            help
                ? 'Ada kendala? Chat Minka aja! Sertakan email akun dan nomor transaksi kalau soal pembayaran.'
                : 'Punya pertanyaan, saran, atau kendala? Tim Mekara siap membantumu.'
        "
        @close="emit('close')"
    >
        <div class="flex flex-col gap-3">
            <ContactRow
                v-if="page.props.whatsapp"
                :icon="whatsapp"
                name="Whatsapp"
                note="Respon lebih cepat"
                :href="chat"
            />
            <ContactRow
                :icon="instagram"
                name="Instagram"
                note="DM kami di @mekarasnbt"
                href="https://www.instagram.com/mekarasnbt"
            />
        </div>
        <a v-if="help" href="/#faq" class="font-medium text-blue-600 hover:underline" @click="emit('close')"
            >Lihat pertanyaan umum</a
        >
    </BrandPopup>
</template>
