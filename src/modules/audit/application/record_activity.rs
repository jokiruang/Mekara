use super::{error::AuditError, ports::ActivityLogRepository};
use crate::modules::audit::domain::ActivityEntry;

const MAX_USER_AGENT: usize = 500;

pub struct RecordActivity<'a, R> {
    logs: &'a R,
}

impl<'a, R: ActivityLogRepository> RecordActivity<'a, R> {
    pub fn new(logs: &'a R) -> Self {
        Self { logs }
    }

    pub async fn execute(&self, mut entry: ActivityEntry) -> Result<(), AuditError> {
        if entry.action.is_sensitive() && !entry.has_reason() {
            return Err(AuditError::ReasonRequired);
        }

        if let Some(ua) = entry.context.user_agent.take() {
            entry.context.user_agent = Some(ua.chars().take(MAX_USER_AGENT).collect())
        }

        self.logs.append(&entry).await
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::modules::audit::domain::{Action, RequestContext};

    #[derive(Default)]
    struct FakeLogs(Mutex<Vec<ActivityEntry>>);

    impl ActivityLogRepository for FakeLogs {
        async fn append(&self, entry: &ActivityEntry) -> Result<(), AuditError> {
            self.0.lock().unwrap().push(entry.clone());
            Ok(())
        }
    }

    fn entry(action: &str) -> ActivityEntry {
        ActivityEntry::new(Action::new(action).unwrap())
    }

    #[tokio::test]
    async fn aksi_biasa_tersimpan_tanpa_alasan() {
        let logs = FakeLogs::default();
        RecordActivity::new(&logs).execute(entry("auth.login")).await.unwrap();
        assert_eq!(logs.0.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn aksi_sensitif_tanpa_alasan_ditolak() {
        let logs = FakeLogs::default();
        let result = RecordActivity::new(&logs).execute(entry("maintenance.enable")).await;
        assert!(matches!(result, Err(AuditError::ReasonRequired)));
        assert!(logs.0.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn aksi_sensitif_dengan_alasan_tersimpan() {
        let logs = FakeLogs::default();
        let e = entry("maintenance.enable").because("Perbaikan server");
        RecordActivity::new(&logs).execute(e).await.unwrap();
        assert_eq!(logs.0.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn user_agent_dipotong_500_karakter() {
        let logs = FakeLogs::default();
        let e = entry("auth.login").from_request(RequestContext {
            ip: None,
            user_agent: Some("a".repeat(900)),
        });
        RecordActivity::new(&logs).execute(e).await.unwrap();
        let saved = logs.0.lock().unwrap();
        assert_eq!(saved[0].context.user_agent.as_ref().unwrap().len(), 500);
    }
}
