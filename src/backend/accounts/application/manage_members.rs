use super::members::{MemberRepository, Profile};
use crate::backend::accounts::domain::{
    AccountStatus, REFERRAL_SOURCES, Role, check_admin_change, check_demotion, check_profile,
};
use crate::shared::AppError;

pub struct ManageMembers<'a, R> {
    members: &'a R,
}

impl<'a, R: MemberRepository> ManageMembers<'a, R> {
    pub fn new(members: &'a R) -> Self {
        Self { members }
    }

    pub async fn set_student_status(&self, id: u64, status: AccountStatus) -> Result<(), AppError> {
        if self.members.lock(id).await?.role != Role::User {
            return Err(AppError::NotFound);
        }
        self.apply(id, status).await
    }

    /// Baris user dikunci dulu, jadi pesanan atau ujian baru tidak bisa menyelip di antara cek dan hapus.
    pub async fn delete_student(&self, id: u64) -> Result<(), AppError> {
        if self.members.lock(id).await?.role != Role::User {
            return Err(AppError::NotFound);
        }
        if self.members.has_history(id).await? {
            return Err(AppError::invalid(
                "Akun ini sudah punya riwayat (pesanan, akses, klaim, ujian, atau laporan), jadi tidak bisa dihapus. Pakai Suspend.",
            ));
        }
        self.members.end_sessions(id).await?;
        self.members.delete(id).await
    }

    pub async fn set_admin_status(&self, actor_id: u64, id: u64, status: AccountStatus) -> Result<(), AppError> {
        let superadmins = self.members.active_superadmins().await?;
        let target = self.members.lock(id).await?;
        check_admin_change(actor_id, &target, status, superadmins).map_err(AppError::invalid)?;
        self.apply(id, status).await
    }

    /// Jalankan di dalam transaksi, supaya dua penurunan bersamaan tidak menghabiskan Superadmin.
    pub async fn demote(&self, id: u64) -> Result<(), AppError> {
        let superadmins = self.members.active_superadmins().await?;
        let target = self.members.lock(id).await?;
        check_demotion(&target, superadmins).map_err(AppError::invalid)?;
        self.members.demote(&target).await?;
        self.members.end_sessions(id).await
    }

    async fn apply(&self, id: u64, status: AccountStatus) -> Result<(), AppError> {
        self.members.set_status(id, status).await?;
        if !status.is_active() {
            self.members.end_sessions(id).await?;
        }
        Ok(())
    }

    pub async fn update_profile(&self, id: u64, profile: &Profile<'_>) -> Result<(), AppError> {
        let problems = check_profile(profile.name, profile.school, profile.domicile);
        if !problems.is_empty() {
            return Err(AppError::Invalid(problems));
        }
        self.members.save_profile(id, profile).await
    }

    pub async fn onboard(&self, id: u64, profile: &Profile<'_>, source: &str, note: &str) -> Result<(), AppError> {
        if !REFERRAL_SOURCES.contains(&source) {
            return Err(AppError::invalid("Pilih dari mana kamu mengetahui Mekara."));
        }
        self.update_profile(id, profile).await?;
        let note: String = note.trim().chars().take(150).collect();
        self.members.onboard(id, source, &note).await
    }
}
