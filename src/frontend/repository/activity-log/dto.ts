export interface ActivityLogRow {
    id: number;
    created_at: string;
    actor_email: string | null;
    actor_role: string | null;
    action: string;
    subject: string | null;
    reason: string | null;
    ip: string | null;
    metadata: Record<string, string>;
}
