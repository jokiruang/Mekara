#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportStatus {
    Pending,
    InReview,
    Resolved,
    Rejected,
}

impl ReportStatus {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pending" => Some(Self::Pending),
            "in_review" => Some(Self::InReview),
            "resolved" => Some(Self::Resolved),
            "rejected" => Some(Self::Rejected),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::InReview => "in_review",
            Self::Resolved => "resolved",
            Self::Rejected => "rejected",
        }
    }

    pub fn is_closed(&self) -> bool {
        matches!(self, Self::Resolved | Self::Rejected)
    }
}

pub const KINDS: [&str; 5] = ["kunci_salah", "soal_salah", "pembahasan_salah", "gambar", "lainnya"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hanya_dua_status_yang_menutup_laporan() {
        assert!(ReportStatus::Resolved.is_closed() && ReportStatus::Rejected.is_closed());
        assert!(!ReportStatus::Pending.is_closed() && !ReportStatus::InReview.is_closed());
        assert_eq!(ReportStatus::parse("selesai"), None);
    }
}
