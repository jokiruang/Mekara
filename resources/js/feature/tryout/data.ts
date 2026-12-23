export const rules: Record<string, string[]> = {
    latihan: [
        'Kamu bebas memilih urutan subtes.',
        'Waktu berjalan per subtes. Subtes yang sudah dimulai harus diselesaikan.',
        'Di antara subtes kamu boleh istirahat atau keluar, lalu melanjutkan kapan saja.',
    ],
    simulasi: [
        'Urutan subtes diacak dan tidak bisa dipilih.',
        'Subtes berpindah otomatis setelah jeda singkat.',
        'Waktu tetap berjalan walaupun halaman ditutup.',
    ],
    subtes: ['Satu subtes dengan satu timer.', 'Waktu tetap berjalan walaupun halaman ditutup.'],
};
export const commonRules = [
    'Pastikan koneksi internetmu stabil. Jawaban tersimpan otomatis setelah dikonfirmasi server.',
    'Selama ujian berjalan, halaman lain tidak bisa dibuka.',
    'Skor adalah indikator latihan internal, bukan skor resmi UTBK.',
];
