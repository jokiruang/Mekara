#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Period {
    AllTime,
    Days30,
    Days90,
    Months12,
}

impl Period {
    /// Nilai yang tidak dikenal dianggap semua waktu.
    pub fn parse(value: &str) -> Self {
        match value {
            "30d" => Self::Days30,
            "90d" => Self::Days90,
            "12m" => Self::Months12,
            _ => Self::AllTime,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AllTime => "",
            Self::Days30 => "30d",
            Self::Days90 => "90d",
            Self::Months12 => "12m",
        }
    }

    /// Panjang periode dalam hari. `None` berarti sejak awal.
    pub fn days(&self) -> Option<i64> {
        match self {
            Self::AllTime => None,
            Self::Days30 => Some(30),
            Self::Days90 => Some(90),
            Self::Months12 => Some(365),
        }
    }

    /// Satuan titik grafik dan jumlah titiknya.
    pub fn buckets(&self) -> (&'static str, i64) {
        match self {
            Self::Days30 => ("day", 30),
            Self::Days90 => ("week", 13),
            Self::Months12 | Self::AllTime => ("month", 12),
        }
    }
}

/// Persentase. `None` (N/A) bila pembaginya nol.
pub fn ratio(part: i64, whole: i64) -> Option<f64> {
    (whole > 0).then_some(part as f64 / whole as f64 * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pembagi_nol_menghasilkan_na() {
        assert_eq!(ratio(0, 0), None);
        assert_eq!(ratio(1, 4), Some(25.0));
    }

    #[test]
    fn periode_asing_jadi_semua_waktu() {
        assert_eq!(Period::parse("1 OR 1=1"), Period::AllTime);
        assert_eq!(Period::parse("30d").as_str(), "30d");
    }
}
