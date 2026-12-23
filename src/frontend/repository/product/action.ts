import { post } from '@/lib/api';
import type { ProductForm } from './dto';

const base = '/admin/superadmin/api/products';

export const saveProduct = (form: ProductForm) =>
    post(form.id ? `${base}/${form.id}` : base, { ...form, content_ids: form.items.map((item) => item.content_id) });
export const changeProduct = (id: number, action: 'publish' | 'unpublish' | 'archive' | 'duplicate') =>
    post(`${base}/${id}/${action}`);
