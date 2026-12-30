export interface InfoPage {
    title: string;
    sections: { heading: string; text: string }[];
}

export const infoPages: Record<string, InfoPage> = {
    tentang: {
        title: 'Tentang Mekara',
        sections: [
            {
                heading: 'Siapa kami',
                text: 'Mekara SNBT adalah tempat latihan dan simulasi UTBK-SNBT untuk siswa yang ingin masuk perguruan tinggi negeri.',
            },
            {
                heading: 'Apa yang kamu dapat',
                text: 'Tryout per subtes, latihan lengkap, dan simulasi bertimer dengan pembahasan, trik cepat, serta performance tracker.',
            },
            {
                heading: 'Tentang skor',
                text: 'Skor di Mekara adalah persentase jawaban benar dan dipakai sebagai indikator latihan. Skor ini bukan skor resmi UTBK.',
            },
        ],
    },
    syarat: {
        title: 'Syarat & Ketentuan',
        sections: [
            {
                heading: 'Akun',
                text: 'Satu orang memakai satu akun Google. Akun tidak boleh dibagikan. Akun yang disalahgunakan bisa ditangguhkan.',
            },
            {
                heading: 'Pembelian',
                text: 'Pembayaran diproses oleh DOKU dan bersifat sekali bayar. Akses aktif setelah pembayaran terverifikasi oleh penyedia pembayaran. Setiap tryout bisa dikerjakan 5 kali.',
            },
            {
                heading: 'Refund',
                text: 'Permintaan refund diajukan lewat Service Center dan diproses sesuai kebijakan serta kemampuan penyedia pembayaran. Refund penuh mencabut akses dari pembelian tersebut.',
            },
            {
                heading: 'Klaim gratis',
                text: 'Satu akun mendapat satu klaim gratis yang disetujui. Klaim divalidasi Admin dan bisa ditolak bila buktinya tidak sesuai.',
            },
            {
                heading: 'Materi',
                text: 'Soal, pembahasan, dan materi unduhan hanya untuk belajar pribadi. Dilarang menjual atau menyebarkannya.',
            },
        ],
    },
    privasi: {
        title: 'Kebijakan Privasi',
        sections: [
            {
                heading: 'Data yang disimpan',
                text: 'Nama, email, dan ID akun Google, asal sekolah, domisili, sumber mengetahui Mekara, riwayat transaksi, serta jawaban dan hasil tryout.',
            },
            {
                heading: 'Pemakaian data',
                text: 'Data dipakai untuk menjalankan akun, memproses pembelian, menampilkan hasil belajar, dan menganalisis layanan. Kami tidak menyimpan data kartu atau rekening.',
            },
            {
                heading: 'Pihak ketiga',
                text: 'Login memakai Google dan pembayaran diproses oleh DOKU.',
            },
            {
                heading: 'Bukti klaim',
                text: 'Tangkapan layar bukti klaim hanya bisa dilihat Admin dan dihapus otomatis setelah 90 hari.',
            },
            { heading: 'Permintaan data', text: 'Hubungi Service Center untuk memperbaiki atau menghapus datamu.' },
        ],
    },
};
