export type PaymentStatus =
    | 'pending'
    | 'paid'
    | 'expired'
    | 'failed'
    | 'refund_pending'
    | 'refunded'
    | 'partial_refund';

export interface TransactionRow {
    id: number;
    invoice: string;
    user_name: string;
    user_email: string;
    product_name: string;
    amount_idr: number;
    refunded_idr: number;
    fee_idr: number | null;
    status: PaymentStatus;
    access_status: 'none' | 'granted' | 'processing' | 'revoked';
    provider_reference: string | null;
    created_at: string;
    paid_at: string | null;
}
