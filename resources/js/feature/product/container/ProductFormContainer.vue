<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { reactive, ref } from 'vue';
import AppIcon from '@/components/ui/AppIcon.vue';
import BaseButton from '@/components/ui/BaseButton.vue';
import BaseSelect from '@/components/ui/BaseSelect.vue';
import FileField from '@/components/ui/FileField.vue';
import FormField from '@/components/ui/FormField.vue';
import IconButton from '@/components/ui/IconButton.vue';
import { uploadImage } from '@/repository/content/action';
import { saveProduct } from '@/repository/product/action';
import type { ProductForm, ProductItem } from '@/repository/product/dto';
import PageTitle from '@/shared/component/PageTitle.vue';
import ProblemList from '@/shared/component/ProblemList.vue';
import ContentPicker from '../component/ContentPicker.vue';
import { emptyProduct, kindOptions, seriesOptions } from '../data';

const props = defineProps<{ product: ProductForm | null }>();

const form = reactive<ProductForm>(props.product ? JSON.parse(JSON.stringify(props.product)) : emptyProduct());
const problems = ref<string[]>([]);
const busy = ref(false);
const uploading = ref(false);
const picking = ref<number | null>(null);

function pick(item: ProductItem) {
    if (picking.value !== null) {
        form.items.splice(picking.value, 1, item);
    }
    picking.value = null;
}

async function attach(file: File) {
    uploading.value = true;
    const result = await uploadImage(file);
    uploading.value = false;
    problems.value = result.problems;
    if (result.data) {
        form.banner_path = result.data.path;
        form.banner_url = result.data.url;
    }
}

async function submit() {
    busy.value = true;
    const result = await saveProduct(form);
    busy.value = false;
    problems.value = result.problems;
    if (result.ok) {
        router.visit('/admin/superadmin/products');
    }
}
</script>

<template>
    <PageTitle
        :title="form.id ? 'Edit Produk' : 'Buat Produk Baru'"
        subtitle="Atur informasi produk, harga, dan konten yang didapat pembeli."
    />
    <form class="flex flex-col gap-6" @submit.prevent="submit">
        <section class="card flex flex-col gap-6">
            <h2 class="card-title">Informasi Produk</h2>
            <div class="grid gap-6 md:grid-cols-2 xl:grid-cols-5">
                <FormField label="Nama Produk"
                    ><input v-model="form.name" required maxlength="150" class="field" placeholder="Practice Single 01"
                /></FormField>
                <FormField label="Jenis Produk"><BaseSelect v-model="form.kind" :options="kindOptions" /></FormField>
                <FormField label="Seri"><BaseSelect v-model="form.series" :options="seriesOptions" /></FormField>
                <FormField label="Harga (Rp)" hint="Rp0 berarti lewat klaim gratis.">
                    <input
                        v-model.number="form.price_idr"
                        type="number"
                        min="0"
                        max="10000000"
                        step="1"
                        required
                        class="field"
                    />
                </FormField>
                <FormField label="Kode Produk">
                    <span class="field flex items-center justify-between bg-gray-50"
                        >{{ form.code || 'Dibuat otomatis' }}<AppIcon name="lock" :size="16"
                    /></span>
                </FormField>
            </div>
            <FormField label="Ringkasan Produk">
                <textarea
                    v-model="form.summary"
                    rows="2"
                    maxlength="300"
                    class="field"
                    placeholder="Satu atau dua kalimat untuk kartu katalog"
                />
            </FormField>
            <FormField label="Deskripsi Produk">
                <textarea
                    v-model="form.description"
                    rows="4"
                    maxlength="5000"
                    class="field"
                    placeholder="Penjelasan lengkap di halaman detail"
                />
            </FormField>
            <FileField
                label="Banner Produk"
                accept="image/png,image/jpeg,image/webp"
                hint="PNG, JPG, atau WebP. Maksimal 2 MB."
                :busy="uploading"
                @pick="attach"
            >
                <img
                    v-if="form.banner_url"
                    :src="form.banner_url"
                    alt="Banner produk"
                    class="max-h-52 self-start rounded-md border border-gray-100"
                />
            </FileField>
        </section>
        <section class="card flex flex-col gap-6">
            <h2 class="card-title">Isi Produk</h2>
            <div
                v-for="(item, index) in form.items"
                :key="item.content_id"
                class="flex items-center justify-between gap-4"
            >
                <div class="min-w-0 font-medium">
                    <p class="truncate">{{ item.title }}</p>
                    <p class="text-xs text-gray-600">{{ item.category }} · {{ item.code }}</p>
                </div>
                <div class="flex gap-2">
                    <IconButton icon="refresh" :label="`Ganti ${item.title}`" @click="picking = index" />
                    <IconButton
                        icon="close"
                        tone="red"
                        :label="`Keluarkan ${item.title}`"
                        @click="form.items.splice(index, 1)"
                    />
                </div>
            </div>
            <div
                v-if="form.kind === 'bundle' || form.items.length === 0"
                class="flex items-center justify-between gap-4"
            >
                <div class="font-medium text-gray-400">
                    <p>Nama TryOut</p>
                    <p class="text-xs">Jenis</p>
                </div>
                <IconButton icon="add" tone="blue" label="Tambah konten" @click="picking = form.items.length" />
            </div>
        </section>
        <ProblemList :problems="problems" />
        <div class="flex justify-end gap-4">
            <BaseButton variant="outline" icon="close" @click="router.visit('/admin/superadmin/products')"
                >Cancel</BaseButton
            >
            <BaseButton type="submit" icon="save" :busy="busy">Simpan</BaseButton>
        </div>
    </form>
    <ContentPicker
        v-if="picking !== null"
        source="/admin/superadmin/api/products/available-contents"
        :product-id="form.id"
        :exclude="form.items.map((item) => item.content_id)"
        @close="picking = null"
        @pick="pick"
    />
</template>
