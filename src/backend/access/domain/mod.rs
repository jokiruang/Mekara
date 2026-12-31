use crate::shared::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Purchase(u64),
    Claim(u64),
    Manual,
}

impl Source {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Purchase(_) => "purchase",
            Self::Claim(_) => "claim",
            Self::Manual => "manual",
        }
    }

    pub fn id(&self) -> Option<u64> {
        match self {
            Self::Purchase(id) | Self::Claim(id) => Some(*id),
            Self::Manual => None,
        }
    }
}

/// Admin hanya boleh mencabut akses manual. Pembelian dan klaim urusan Superadmin.
pub fn may_revoke(source_kind: &str, is_superadmin: bool) -> Result<(), AppError> {
    if is_superadmin || source_kind == "manual" {
        Ok(())
    } else {
        Err(AppError::invalid("Akses ini hanya bisa dicabut Superadmin."))
    }
}

pub const PROOF_KINDS: [&str; 6] = ["community", "ig_follow", "group_1", "group_2", "group_3", "ig_story"];

pub fn proof_label(kind: &str) -> String {
    match kind {
        "community" => "Bukti join Mekara Community".into(),
        "ig_follow" => "Bukti follow Instagram @mekarasnbt".into(),
        "ig_story" => "Bukti repost ke Instagram Story".into(),
        _ => format!("Bukti share grup {}", kind.trim_start_matches("group_")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_tidak_bisa_mencabut_pembelian() {
        assert!(may_revoke("purchase", false).is_err());
        assert!(may_revoke("claim", false).is_err());
        assert!(may_revoke("manual", false).is_ok());
        assert!(may_revoke("purchase", true).is_ok());
    }
}
