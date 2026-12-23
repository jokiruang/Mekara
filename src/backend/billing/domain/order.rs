#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderStatus {
    Pending,
    Paid,
    Expired,
    Failed,
}

/// Status menurut Midtrans, sudah disederhanakan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderStatus {
    Pending,
    Paid,
    Expired,
    Failed,
    Refunded,
    /// Status yang tidak kita kenal. Dicatat saja, tidak mengubah apa pun.
    Other,
}

impl ProviderStatus {
    pub fn from_midtrans(transaction_status: &str, fraud_status: Option<&str>) -> Self {
        match transaction_status {
            "settlement" | "capture" if matches!(fraud_status, None | Some("accept")) => Self::Paid,
            "pending" | "authorize" => Self::Pending,
            "expire" => Self::Expired,
            "deny" | "cancel" | "failure" => Self::Failed,
            "refund" | "partial_refund" => Self::Refunded,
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
            (Self::Pending, ProviderStatus::Expired) => Some(Self::Expired),
            (Self::Pending, ProviderStatus::Failed) => Some(Self::Failed),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_paid_tidak_pernah_mundur() {
        for provider in [
            ProviderStatus::Pending,
            ProviderStatus::Paid,
            ProviderStatus::Expired,
            ProviderStatus::Failed,
            ProviderStatus::Refunded,
        ] {
            assert_eq!(OrderStatus::Paid.next(provider), None);
        }
    }

    #[test]
    fn pembayaran_terlambat_tetap_dihitung() {
        assert_eq!(OrderStatus::Expired.next(ProviderStatus::Paid), Some(OrderStatus::Paid));
    }

    #[test]
    fn settlement_dengan_fraud_tidak_dianggap_lunas() {
        assert_eq!(
            ProviderStatus::from_midtrans("settlement", Some("accept")),
            ProviderStatus::Paid
        );
        assert_eq!(
            ProviderStatus::from_midtrans("settlement", Some("deny")),
            ProviderStatus::Other
        );
    }
}
