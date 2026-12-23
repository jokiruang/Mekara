export type ClaimStatus = 'pending_review' | 'approved' | 'rejected';

export interface ClaimProof {
    id: number;
    label: string;
    url: string;
}

export interface ClaimRow {
    id: number;
    code: string;
    user_name: string;
    user_email: string;
    product_name: string;
    status: ClaimStatus;
    reject_reason: string | null;
    reviewed_by: string | null;
    submitted_at: string;
    proofs: ClaimProof[];
}
