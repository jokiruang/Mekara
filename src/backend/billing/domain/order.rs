#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderStatus {
    Pending,
    Paid,
    Expired,
    Failed,
}

/// Status menurut DOKU, sudah disederhanakan. Kedaluwarsa ditentukan jam kita sendiri, bukan DOKU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderStatus {
    Pending,
    Paid,
    /// Status yang tidak kita kenal. Dicatat saja, tidak mengubah apa pun.
    Other,
}

impl ProviderStatus {
    pub fn from_notification(status: &str) -> Self {
        match status {
            "SUCCESS" => Self::Paid,
            // Satu percobaan yang gagal tidak menutup pesanan: QR atau halaman bayar yang sama masih bisa dipakai.
            "PENDING" | "REDIRECT" | "FAILED" | "EXPIRED" | "TIMEOUT" => Self::Pending,
            _ => Self::Other,
        }
    }

    /// Kode standar SNAP: 00 lunas, 01 sampai 03 menunggu, 05 batal, 06 gagal, 07 belum ada.
    pub fn from_query(code: &str) -> Self {
        match code {
            "00" => Self::Paid,
            "01" | "02" | "03" | "05" | "06" | "07" => Self::Pending,
            _ => Self::Other,
        }
    }
}

impl OrderStatus {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pending" => Some(Self::Pending),
            "paid" => Some(Self::Paid),
            "expired" => Some(Self::Expired),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Paid => "paid",
            Self::Expired => "expired",
            Self::Failed => "failed",
        }
    }

    /// Perpindahan status yang sah. `None` berarti notifikasi berulang atau terlambat, jadi diabaikan.
    /// Pembayaran yang masuk setelah order kedaluwarsa tetap dihitung, karena uangnya sudah diterima.
    pub fn next(self, provider: ProviderStatus) -> Option<Self> {
        match (self, provider) {
            (Self::Pending | Self::Expired | Self::Failed, ProviderStatus::Paid) => Some(Self::Paid),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_paid_tidak_pernah_mundur() {
        for provider in [ProviderStatus::Pending, ProviderStatus::Paid, ProviderStatus::Other] {
            assert_eq!(OrderStatus::Paid.next(provider), None);
        }
    }

    #[test]
    fn pembayaran_terlambat_tetap_dihitung() {
        assert_eq!(OrderStatus::Expired.next(ProviderStatus::Paid), Some(OrderStatus::Paid));
    }

    #[test]
    fn hanya_status_sukses_yang_dianggap_lunas() {
        assert_eq!(ProviderStatus::from_notification("SUCCESS"), ProviderStatus::Paid);
        assert_eq!(ProviderStatus::from_notification("FAILED"), ProviderStatus::Pending);
        assert_eq!(ProviderStatus::from_notification("REFUNDED"), ProviderStatus::Other);
        assert_eq!(ProviderStatus::from_query("00"), ProviderStatus::Paid);
        assert_eq!(ProviderStatus::from_query("03"), ProviderStatus::Pending);
        assert_eq!(ProviderStatus::from_query("04"), ProviderStatus::Other);
        assert_eq!(ProviderStatus::from_query(""), ProviderStatus::Other);
    }
}
