export interface AdminRow {
    id: number;
    code: string;
    name: string;
    email: string;
    phone: string | null;
    role: 'admin' | 'SuperAdmin' | 'undangan';
    status: 'active' | 'suspended' | 'inactive' | 'invited';
    is_self: boolean;
}
