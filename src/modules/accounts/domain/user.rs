use super::{AccountStatus, Role};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub role: Role,
    pub status: AccountStatus,
    pub google_id: Option<String>,
}

impl User {
    pub fn can_login(&self) -> bool {
        self.status.is_active()
    }

    /// Gate G4: role DAN status dicek bersamaan.
    pub fn can_access(&self, required: Role) -> bool {
        self.can_login() && self.role.satisfies(required)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user_with(role: Role, status: AccountStatus) -> User {
        User {
            id: 1,
            name: "Test".into(),
            email: "tes@example.com".into(),
            google_id: None,
            role,
            status,
        }
    }

    #[test]
    fn admin_aktif_boleh_masuk_panel_admin() {
        let admin = user_with(Role::Admin, AccountStatus::Active);

        assert!(admin.can_access(Role::Admin))
    }

    #[test]
    fn admin_tidak_boleh_masuk_area_superadmin() {
        let admin = user_with(Role::Admin, AccountStatus::Active);
        assert!(!admin.can_access(Role::SuperAdmin));
    }

    #[test]
    fn superadmin_punya_semua_kewenangan_admin() {
        let superadmin = user_with(Role::SuperAdmin, AccountStatus::Active);
        assert!(superadmin.can_access(Role::Admin));
    }

    #[test]
    fn user_biasa_tidak_boleh_masuk_panel_admin() {
        let user = user_with(Role::User, AccountStatus::Active);
        assert!(!user.can_access(Role::Admin));
    }

    #[test]
    fn admin_yang_disuspend_ditolak() {
        let admin = user_with(Role::Admin, AccountStatus::Suspended);
        assert!(!admin.can_access(Role::Admin));
    }

    #[test]
    fn role_tidak_dikenal_ditolak() {
        assert!("hacker".parse::<Role>().is_err());
    }
}
