import type { ApiResult } from '@/types';

const messages: Record<number, string> = {
    401: 'Sesi kamu habis. Muat ulang halaman lalu login lagi.',
    403: 'Kamu tidak punya akses untuk aksi ini.',
    404: 'Data tidak ditemukan. Mungkin sudah dihapus.',
    413: 'Ukuran file terlalu besar.',
    429: 'Terlalu banyak permintaan. Tunggu sebentar lalu coba lagi.',
    503: 'Mekara sedang dalam pemeliharaan.',
};

function csrfToken(): string {
    const cookie = document.cookie.split('; ').find((item) => item.startsWith('XSRF-TOKEN='));
    return cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '';
}

async function send<T>(url: string, body: BodyInit, headers: Record<string, string> = {}): Promise<ApiResult<T>> {
    try {
        const response = await fetch(url, {
            method: 'POST',
            headers: { Accept: 'application/json', 'X-XSRF-TOKEN': csrfToken(), ...headers },
            body,
        });

        if (response.ok) {
            return (await response.json()) as ApiResult<T>;
        }

        return {
            ok: false,
            retry: response.status === 429 || response.status >= 500,
            problems: [messages[response.status] ?? `Server gagal memproses (${response.status}).`],
        };
    } catch {
        return { ok: false, retry: true, problems: ['Tidak bisa terhubung ke server. Cek koneksimu.'] };
    }
}

export function post<T = unknown>(
    url: string,
    body: unknown = {},
    headers: Record<string, string> = {},
): Promise<ApiResult<T>> {
    return send<T>(url, JSON.stringify(body), { 'Content-Type': 'application/json', ...headers });
}

export function upload<T = unknown>(url: string, body: FormData): Promise<ApiResult<T>> {
    return send<T>(url, body);
}

export async function getJson<T>(url: string): Promise<T | null> {
    try {
        const response = await fetch(url, { headers: { Accept: 'application/json' } });
        return response.ok ? ((await response.json()) as T) : null;
    } catch {
        return null;
    }
}
