import type { AccessSource } from '@/repository/access/dto';

export type AccountStatus = 'active' | 'suspended' | 'inactive';

export interface UserRow {
    id: number;
    code: string;
    name: string;
    email: string;
    school: string | null;
    domicile: string | null;
    source: string | null;
    status: AccountStatus;
}

export interface UserAccess {
    entitlement_id: number;
    source: AccessSource;
    content_title: string;
    attempts_left: number;
}

export interface UserDetail {
    registered_at: string;
    last_login_at: string | null;
    paid_total_idr: number;
    accesses: UserAccess[];
}
