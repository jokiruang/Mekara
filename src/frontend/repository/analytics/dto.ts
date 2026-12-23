export interface Trend {
    labels: string[];
    values: number[];
}

export interface LabeledValue {
    label: string;
    value: number;
}

export interface DashboardData {
    students: number;
    revenue_idr: number;
    active_products: number;
    pending_claims: number;
    revenue_trend: Trend;
    registration_trend: Trend;
}

export interface BusinessData {
    gross_idr: number;
    refund_idr: number;
    after_refund_idr: number;
    fee_idr: number;
    net_idr: number;
    paying_users: number;
    trend: Trend;
    revenue_by_product: LabeledValue[];
    sales_by_product: LabeledValue[];
    sales_by_kind: LabeledValue[];
}

export interface SourceRow {
    source: string;
    registered: number;
    paid_conversion: number | null;
    claim_conversion: number | null;
}

export interface MarketingData {
    students: number;
    paid_conversion: number | null;
    claim_conversion: number | null;
    trend: { labels: string[]; registered: number[]; paying: number[] };
    acquisition: LabeledValue[];
    revenue_by_source: LabeledValue[];
    sources: SourceRow[];
}
