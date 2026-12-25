export type ProductStatus = 'draft' | 'published' | 'unpublished' | 'archived';

export interface ProductRow {
    id: number;
    code: string;
    name: string;
    kind: 'single' | 'bundle';
    series: string;
    price_idr: number;
    status: ProductStatus;
    item_count: number;
}

export interface ProductItem {
    content_id: number;
    code: string;
    title: string;
    category: string;
}

export interface ProductForm {
    id: number | null;
    code: string;
    name: string;
    kind: 'single' | 'bundle';
    series: string;
    price_idr: number;
    summary: string;
    description: string;
    banner_path: string | null;
    banner_url: string | null;
    status: ProductStatus;
    items: ProductItem[];
}

export type ProductChange = 'publish' | 'unpublish' | 'archive' | 'unarchive' | 'duplicate';
