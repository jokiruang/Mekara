const zone = 'Asia/Jakarta';
const rupiahFormat = new Intl.NumberFormat('id-ID');
const dateFormat = new Intl.DateTimeFormat('id-ID', {
    day: '2-digit',
    month: 'short',
    year: 'numeric',
    timeZone: zone,
});
const timeFormat = new Intl.DateTimeFormat('id-ID', { hour: '2-digit', minute: '2-digit', timeZone: zone });

export const rupiah = (value: number) => `Rp${rupiahFormat.format(value)}`;
export const angka = (value: number) => rupiahFormat.format(value);
export const persen = (value: number | null) =>
    value === null ? 'N/A' : `${rupiahFormat.format(Math.round(value * 10) / 10)}%`;
export const tanggal = (value: string | null) => (value ? dateFormat.format(new Date(value)) : '-');
export const jam = (value: string | null) => (value ? `${timeFormat.format(new Date(value))} WIB` : '');
export const waktu = (value: string | null) => (value ? `${tanggal(value)}, ${jam(value)}` : '-');

export function inisial(name: string): string {
    const words = name.trim().split(/\s+/);
    const letters = words.length > 1 ? words[0][0] + words[1][0] : words[0].slice(0, 2);
    return letters.toUpperCase();
}

export function durasi(seconds: number): string {
    const minutes = Math.floor(seconds / 60);
    return minutes ? `${minutes} menit ${seconds % 60} detik` : `${seconds} detik`;
}
