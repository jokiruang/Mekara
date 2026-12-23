import { getJson, post, upload } from '@/lib/api';
import type { StudentOrder } from './dto';

export const checkout = (product_id: number, key: string) =>
    post('/api/checkout', { product_id }, { 'Idempotency-Key': key });
export const fetchOrder = (id: number) => getJson<StudentOrder>(`/api/orders/${id}`);
export const toggleProductFavorite = (id: number) => post(`/api/products/${id}/favorite`);

export function submitClaim(product: number, files: Record<string, File>) {
    const form = new FormData();
    for (const [kind, file] of Object.entries(files)) {
        form.append(kind, file);
    }
    return upload(`/api/claims/${product}`, form);
}
