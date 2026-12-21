use super::{error::SettingsError, ports::SettingsRepository};
use crate::modules::accounts::domain::Role;
use crate::modules::audit::application::{ActivityLogRepository, RecordActivity};
use crate::modules::audit::domain::{Action, ActivityEntry, Actor, RequestContext};
use crate::modules::settings::domain::MaintenanceMode;

pub struct SetMaintenanceInput {
    pub actor: Actor,
    pub enable: bool,
    pub message: String,
    pub reason: String,
    pub context: RequestContext,
}

pub struct SetMaintenance<'a, S, L> {
    settings: &'a S,
    logs: &'a L,
}

impl<'a, S: SettingsRepository, L: ActivityLogRepository> SetMaintenance<'a, S, L> {
    pub fn new(settings: &'a S, logs: &'a L) -> Self {
        Self { settings, logs }
    }

    pub async fn execute(&self, input: SetMaintenanceInput) -> Result<MaintenanceMode, SettingsError> {
        if input.actor.role != Role::SuperAdmin.as_str() {
            return Err(SettingsError::Forbidden);
        }

        let mode = if input.enable {
            MaintenanceMode::on(&input.message)?
        } else {
            MaintenanceMode::off()
        };

        let action = if input.enable {
            "maintenance.enable"
        } else {
            "maintenance.disable"
        };

        let mut entry = ActivityEntry::new(Action::new(action).expect("format aksi tetap"))
            .by(input.actor.clone())
            .on("site_settings", 1)
            .because(&input.reason)
            .from_request(input.context);

        if let Some(message) = mode.message() {
            entry = entry.with("pesan", message);
        }

        RecordActivity::new(self.logs).execute(entry).await?;
        self.settings.set_maintenance_mode(&mode, input.actor.id).await?;
        Ok(mode)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::modules::audit::application::AuditError;

    #[derive(Default)]
    struct FakeSettings(Mutex<MaintenanceMode>);

    impl SettingsRepository for FakeSettings {
        async fn get_maintenance_mode(&self) -> Result<MaintenanceMode, SettingsError> {
            Ok(self.0.lock().unwrap().clone())
        }

        async fn set_maintenance_mode(&self, mode: &MaintenanceMode, _by: u64) -> Result<(), SettingsError> {
            *self.0.lock().unwrap() = mode.clone();
            Ok(())
        }
    }

    #[derive(Default)]
    struct FakeLogs(Mutex<Vec<ActivityEntry>>);

    impl ActivityLogRepository for FakeLogs {
        async fn append(&self, entry: &ActivityEntry) -> Result<(), AuditError> {
            self.0.lock().unwrap().push(entry.clone());
            Ok(())
        }
    }

    fn input(role: &str, enable: bool, message: &str, reason: &str) -> SetMaintenanceInput {
        SetMaintenanceInput {
            actor: Actor {
                id: 1,
                email: "a@example.com".into(),
                role: role.into(),
            },
            enable,
            message: message.into(),
            reason: reason.into(),
            context: RequestContext::default(),
        }
    }

    #[tokio::test]
    async fn superadmin_menyalakan_maintenance() {
        let (settings, logs) = (FakeSettings::default(), FakeLogs::default());
        SetMaintenance::new(&settings, &logs)
            .execute(input(Role::SuperAdmin.as_str(), true, "Perbaikan", "Update server"))
            .await
            .unwrap();
        assert!(settings.0.lock().unwrap().is_enabled());
        assert_eq!(logs.0.lock().unwrap()[0].action.as_str(), "maintenance.enable");
    }

    #[tokio::test]
    async fn admin_ditolak() {
        let (settings, logs) = (FakeSettings::default(), FakeLogs::default());
        let result = SetMaintenance::new(&settings, &logs)
            .execute(input(Role::Admin.as_str(), true, "Perbaikan", "Update"))
            .await;
        assert!(matches!(result, Err(SettingsError::Forbidden)));
        assert!(!settings.0.lock().unwrap().is_enabled());
    }

    #[tokio::test]
    async fn tanpa_alasan_ditolak_dan_tidak_berubah() {
        let (settings, logs) = (FakeSettings::default(), FakeLogs::default());
        let result = SetMaintenance::new(&settings, &logs)
            .execute(input(Role::SuperAdmin.as_str(), true, "Perbaikan", "  "))
            .await;
        assert!(matches!(result, Err(SettingsError::Audit(AuditError::ReasonRequired))));
        assert!(!settings.0.lock().unwrap().is_enabled());
    }

    #[tokio::test]
    async fn pesan_kosong_ditolak() {
        let (settings, logs) = (FakeSettings::default(), FakeLogs::default());
        let result = SetMaintenance::new(&settings, &logs)
            .execute(input(Role::SuperAdmin.as_str(), true, "", "Update"))
            .await;
        assert!(matches!(result, Err(SettingsError::Domain(_))));
        assert!(logs.0.lock().unwrap().is_empty());
    }
}
