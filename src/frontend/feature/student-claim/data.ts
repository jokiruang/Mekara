import { communityUrl } from '@/lib/links';

export const requirements = [
    { text: 'Join Mekara Community', count: 1, link: { label: 'Buka Mekara Community', href: communityUrl } },
    {
        text: 'Follow Instagram @mekarasnbt',
        count: 1,
        link: { label: 'Buka Instagram', href: 'https://www.instagram.com/mekarasnbt' },
    },
    {
        text: 'Bagikan poster dan jarkoman ke 3 grup berbeda di luar Mekara Community',
        count: 3,
        link: {
            label: 'Ambil poster dan jarkoman',
            href: 'https://drive.google.com/drive/folders/1wEXkuOWUU7n_XgkRESh2-oL3xWCLwdAn',
        },
    },
    { text: 'Repost postingan Free Tryout ke Instagram Story dan tag @mekarasnbt', count: 1 },
];

export const proofs = [
    { kind: 'community', label: 'Bukti join Mekara Community' },
    { kind: 'ig_follow', label: 'Bukti follow Instagram @mekarasnbt' },
    ...[1, 2, 3].map((number) => ({ kind: `group_${number}`, label: `Bukti share grup ${number}` })),
    { kind: 'ig_story', label: 'Bukti repost ke Instagram Story' },
];
