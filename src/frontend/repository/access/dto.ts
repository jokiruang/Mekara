export type AccessSource = 'purchase' | 'claim' | 'manual';

export interface AccessRow {
    id: number;
    user_name: string;
    user_email: string;
    content_title: string;
    content_code: string;
    source: AccessSource;
    reason: string | null;
    granted_by: string | null;
    created_at: string;
    revoked_at: string | null;
    revoke_reason: string | null;
}
