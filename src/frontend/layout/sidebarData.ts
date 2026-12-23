export interface SidebarItem {
    label: string;
    href: string;
    icon: string;
    badge?: 'pending_claims';
}

export interface SidebarSection {
    title: string;
    items: SidebarItem[];
}

const contents = { label: 'TryOut List', href: '/admin/contents', icon: 'stack-hexagon' };
const reports = { label: 'Laporan Soal', href: '/admin/reports', icon: 'flag' };
const claims = { label: 'Free Claim', href: '/admin/claims', icon: 'verified', badge: 'pending_claims' as const };
const access = { label: 'Tryout Access', href: '/admin/access', icon: 'key' };
const logs = { label: 'Activity Logs', href: '/admin/activity-logs', icon: 'history' };

export const adminSections: SidebarSection[] = [
    { title: 'Product & Sales', items: [contents, reports, claims, access] },
    { title: 'System Management', items: [logs] },
];

export const superadminSections: SidebarSection[] = [
    {
        title: 'Overview',
        items: [
            { label: 'Dashboard', href: '/admin/superadmin', icon: 'widgets' },
            { label: 'Business Analytics', href: '/admin/superadmin/business', icon: 'playing-cards' },
            { label: 'Marketing Analytics', href: '/admin/superadmin/marketing', icon: 'sell' },
        ],
    },
    {
        title: 'Product & Sales',
        items: [
            contents,
            { label: 'Product List', href: '/admin/superadmin/products', icon: 'shopping-bag' },
            { label: 'Transactions', href: '/admin/superadmin/transactions', icon: 'wallet' },
            claims,
            access,
            reports,
        ],
    },
    {
        title: 'User Management',
        items: [
            { label: 'User Management', href: '/admin/superadmin/users', icon: 'person' },
            { label: 'Admin Management', href: '/admin/superadmin/admins', icon: 'admin-panel' },
        ],
    },
    {
        title: 'System Management',
        items: [logs, { label: 'Settings', href: '/admin/superadmin/settings', icon: 'settings' }],
    },
];

export function isActive(href: string, url: string): boolean {
    const path = url.split('?')[0];
    return href === '/admin/superadmin' ? path === href : path === href || path.startsWith(`${href}/`);
}
