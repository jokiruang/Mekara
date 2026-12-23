export interface AuthUser {
    name: string;
    email: string;
    role: 'user' | 'admin' | 'SuperAdmin';
}

export interface ApiResult<T = unknown> {
    ok: boolean;
    id?: number | null;
    problems: string[];
    reauth?: boolean;
    /** Gagal karena jaringan atau server sibuk, jadi boleh dicoba lagi. */
    retry?: boolean;
    data?: T;
}

export interface Paged<T> {
    items: T[];
    page: number;
    per_page: number;
    total: number;
}

export interface Option {
    value: string;
    label: string;
}

export interface Column {
    key: string;
    label: string;
    align?: 'left' | 'center';
}

export type Tone = 'blue' | 'gray' | 'yellow' | 'red';

export interface RowAction {
    label: string;
    icon: string;
    danger?: boolean;
    run: () => void;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            auth: { user: AuthUser | null };
            pending_claims: number;
            whatsapp: string | null;
        };
    }
}
