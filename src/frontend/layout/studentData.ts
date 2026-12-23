export const seriesOrder = ['discovery', 'practice', 'simulation', 'focus', 'journey'];
export const seriesName = (series: string) => `${series.charAt(0).toUpperCase()}${series.slice(1)} Series`;

export const studentMenu = [
    { label: 'Dashboard', href: '/dashboard', icon: 'widgets' },
    { label: 'Paket Saya', href: '/my-tryouts', icon: 'playing-cards' },
    { label: 'Performa', href: '/performance', icon: 'history' },
    { label: 'Favorit', href: '/favorites', icon: 'star' },
    { label: 'Riwayat Pembelian', href: '/orders', icon: 'receipt' },
    { label: 'Profil Saya', href: '/profile', icon: 'person' },
    { label: 'Pusat Bantuan', href: '/support', icon: 'support' },
];

export const publicMenu = [
    { label: 'Panduan', href: '/#panduan' },
    { label: 'FAQ', href: '/#faq' },
    { label: 'Hubungi Kami', href: '/support' },
];
