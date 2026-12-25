pub const IDLE_LIMIT_SECS: i64 = 30 * 60;
/// Sama dengan umur cookie ingat-saya di `app.rs`. Setelah ini harus login Google lagi.
pub const ABSOLUTE_LIMIT_SECS: i64 = 7 * 24 * 60 * 60;
pub const CONFIRMATION_LIMIT_SECS: i64 = 15 * 60;

/// Gate G7: login Google terakhir lebih dari 15 menit harus diulang sebelum aksi sensitif.
pub fn needs_confirmation(confirmed_at: Option<i64>, now: i64) -> bool {
    confirmed_at.is_none_or(|at| now - at > CONFIRMATION_LIMIT_SECS)
}

#[derive(Debug, PartialEq, Eq)]
pub enum SessionCheck {
    Active,
    Missing,
    IdleExpired,
    MaxExpired,
}

impl SessionCheck {
    pub fn reason(&self) -> &'static str {
        match self {
            Self::Active => "aktif",
            Self::Missing => "penanda sesi tidak ada",
            Self::IdleExpired => "tidak aktif lebih dari 30 menit",
            Self::MaxExpired => "login lebih dari 7 hari",
        }
    }
}

pub fn check_internal_session(login_at: Option<i64>, last_seen: Option<i64>, now: i64) -> SessionCheck {
    let (Some(login_at), Some(last_seen)) = (login_at, last_seen) else {
        return SessionCheck::Missing;
    };

    if now - login_at > ABSOLUTE_LIMIT_SECS {
        SessionCheck::MaxExpired
    } else if now - last_seen > IDLE_LIMIT_SECS {
        SessionCheck::IdleExpired
    } else {
        SessionCheck::Active
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_000_000;

    #[test]
    fn sesi_baru_aktif() {
        assert_eq!(
            check_internal_session(Some(NOW - 60), Some(NOW - 60), NOW),
            SessionCheck::Active
        );
    }

    #[test]
    fn konfirmasi_berlaku_15_menit() {
        assert!(!needs_confirmation(Some(NOW - 900), NOW));
        assert!(needs_confirmation(Some(NOW - 901), NOW));
        assert!(needs_confirmation(None, NOW));
    }

    #[test]
    fn idle_lebih_30_menit_kedaluwarsa() {
        assert_eq!(
            check_internal_session(Some(NOW - 3_600), Some(NOW - 1_801), NOW),
            SessionCheck::IdleExpired
        );
    }

    #[test]
    fn lebih_7_hari_kedaluwarsa_walau_aktif() {
        assert_eq!(
            check_internal_session(Some(NOW - 604_801), Some(NOW - 10), NOW),
            SessionCheck::MaxExpired
        );
    }

    #[test]
    fn penanda_hilang_dianggap_kedaluwarsa() {
        assert_eq!(check_internal_session(None, Some(NOW), NOW), SessionCheck::Missing);
    }
}
