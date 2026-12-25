use super::{AccountStatus, Role, User};

pub const REFERRAL_SOURCES: [&str; 8] = [
    "instagram",
    "tiktok",
    "whatsapp",
    "threads",
    "twitter",
    "sekolah",
    "teman",
    "lainnya",
];

/// `active_superadmins` dihitung sebelum perubahan.
pub fn check_admin_change(
    actor_id: u64,
    target: &User,
    status: AccountStatus,
    active_superadmins: i64,
) -> Result<(), &'static str> {
    if !target.role.is_internal() {
        return Err("Akun ini bukan akun internal.");
    }
    if status == AccountStatus::Active {
        return Ok(());
    }
    if target.id == actor_id {
        return Err("Kamu tidak bisa menonaktifkan akunmu sendiri.");
    }
    if target.role == Role::SuperAdmin && target.status.is_active() && active_superadmins <= 1 {
        return Err("Superadmin aktif terakhir tidak bisa dinonaktifkan.");
    }
    Ok(())
}

/// `active_superadmins` dihitung sebelum perubahan.
pub fn check_demotion(target: &User, active_superadmins: i64) -> Result<(), &'static str> {
    if !target.role.is_internal() {
        return Err("Akun ini sudah user biasa.");
    }
    if target.role == Role::SuperAdmin && target.status.is_active() && active_superadmins <= 1 {
        return Err("Superadmin aktif terakhir tidak bisa diturunkan. Jadikan akun lain Superadmin dulu.");
    }
    Ok(())
}

pub fn check_profile(name: &str, school: &str, domicile: &str) -> Vec<String> {
    [
        ("Nama lengkap", name, 100),
        ("Asal sekolah", school, 150),
        ("Domisili", domicile, 150),
    ]
    .into_iter()
    .filter(|(_, value, max)| value.trim().is_empty() || value.chars().count() > *max)
    .map(|(label, _, max)| format!("{label} wajib diisi, maksimal {max} karakter."))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(id: u64, role: Role) -> User {
        User {
            id,
            name: "A".into(),
            email: "a@example.com".into(),
            role,
            status: AccountStatus::Active,
            google_id: None,
        }
    }

    #[test]
    fn superadmin_terakhir_dilindungi() {
        let target = account(2, Role::SuperAdmin);
        assert!(check_admin_change(1, &target, AccountStatus::Inactive, 1).is_err());
        assert!(check_admin_change(1, &target, AccountStatus::Inactive, 2).is_ok());
    }

    #[test]
    fn tidak_bisa_menonaktifkan_diri_sendiri_atau_siswa() {
        assert!(check_admin_change(2, &account(2, Role::Admin), AccountStatus::Inactive, 3).is_err());
        assert!(check_admin_change(1, &account(2, Role::User), AccountStatus::Inactive, 3).is_err());
    }

    #[test]
    fn hanya_akun_internal_yang_bisa_diturunkan() {
        assert!(check_demotion(&account(1, Role::SuperAdmin), 1).is_err());
        assert!(check_demotion(&account(1, Role::SuperAdmin), 2).is_ok());
        assert!(check_demotion(&account(1, Role::Admin), 1).is_ok());
        assert!(check_demotion(&account(1, Role::User), 2).is_err());
    }

    #[test]
    fn profil_wajib_lengkap() {
        assert!(check_profile("Zaid", "SMA 1", "Malang").is_empty());
        assert_eq!(check_profile("Zaid", " ", "").len(), 2);
    }
}
