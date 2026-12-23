import type { StudentOrder } from '@/repository/store/dto';

export const orderStatus: Record<StudentOrder['status'], { label: string; tone: string }> = {
    pending: { label: 'Menunggu', tone: 'bg-yellow-200 text-gray-800' },
    paid: { label: 'Berhasil', tone: 'bg-green-600 text-white' },
    expired: { label: 'Kedaluwarsa', tone: 'bg-gray-600 text-white' },
    failed: { label: 'Gagal', tone: 'bg-red-500 text-white' },
    refund_pending: { label: 'Refund diproses', tone: 'bg-yellow-200 text-gray-800' },
    refunded: { label: 'Direfund', tone: 'bg-gray-600 text-white' },
    partial_refund: { label: 'Refund sebagian', tone: 'bg-gray-600 text-white' },
};
