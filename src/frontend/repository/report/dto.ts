export type ReportStatus = 'pending' | 'in_review' | 'resolved' | 'rejected';

export interface ReportRow {
    id: number;
    question_id: number;
    content_id: number;
    content_title: string;
    location: string;
    question_body: string;
    current_key: string;
    excluded: boolean;
    kind: string;
    note: string;
    user_name: string;
    status: ReportStatus;
    resolution_note: string | null;
    created_at: string;
}
