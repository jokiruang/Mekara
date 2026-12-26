/** Tujuh subtes yang berlaku sejak SNBT 2027. */
export const activeSubtestLabel: Record<string, string> = {
    pu: 'Penalaran Umum',
    ppu: 'Pengetahuan dan Pemahaman Umum',
    pbm: 'Pemahaman Bacaan dan Menulis',
    pk: 'Pengetahuan Kuantitatif',
    lip: 'Literasi Ilmu Pengetahuan',
    lbe: 'Literasi Bahasa Inggris',
    pm: 'Penalaran Matematika',
};

/** LBI sudah diganti LIP. Namanya disimpan supaya nilai lama tetap terbaca apa adanya. */
export const subtestLabel: Record<string, string> = { ...activeSubtestLabel, lbi: 'Literasi Bahasa Indonesia' };

/** Penggolongan soal di dalam LIP, bukan subtes tersendiri. */
export const domainLabel: Record<string, string> = { saintek: 'Saintek', soshum: 'Soshum' };

export const subtestColor: Record<string, string> = {
    pu: '#8f5cf0',
    ppu: '#12a573',
    pbm: '#eab500',
    pk: '#fe6e02',
    pm: '#ff3d33',
    lip: '#ff7b75',
    lbi: '#ff7b75',
    lbe: '#0150fe',
};

export const categoryLabel: Record<string, string> = { latihan: 'Latihan', simulasi: 'Simulasi', subtes: 'Subtes' };
