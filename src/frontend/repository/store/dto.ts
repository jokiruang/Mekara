import type { ClaimStatus } from '@/repository/claim/dto';

export interface StoreItem {
    content_id: number;
    title: string;
    category: string;
    subtests: string[] | null;
    question_count: number;
    duration_minutes: number;
}

export interface StoreProduct {
    id: number;
    name: string;
    kind: 'single' | 'bundle';
    series: string;
    price_idr: number;
    summary: string;
    description: string;
    banner_url: string | null;
    items: StoreItem[];
    owned: boolean;
    favorite: boolean;
}

export interface StudentOrder {
    id: number;
    invoice: string;
    product_id: number;
    product_name: string;
    amount_idr: number;
    refunded_idr: number;
    status: 'pending' | 'paid' | 'expired' | 'failed' | 'refund_pending' | 'refunded' | 'partial_refund';
    access_status: 'none' | 'processing' | 'granted' | 'revoked';
    qr_content: string | null;
    payment_url: string | null;
    created_at: string;
    expires_at: string;
    paid_at: string | null;
}

export interface StudentClaim {
    code: string;
    product_id: number;
    product_name: string;
    status: ClaimStatus;
    reject_reason: string | null;
    submitted_at: string;
}
