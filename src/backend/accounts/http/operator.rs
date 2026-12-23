use std::future::Future;

use laravel::auth::Auth;
use laravel::prelude::*;

use super::{current_actor, unix_now};
use crate::backend::accounts::domain::needs_confirmation;
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::audit::domain::{Action, ActivityEntry, Actor, RequestContext};
use crate::backend::audit::http::{context_from, record};
use crate::shared::AppError;
use crate::shared::db::atomic;
use crate::shared::http::{ApiResult, respond};

pub const CONFIRMED_AT: &str = "internal_confirmed_at";

/// Admin yang sedang bekerja: menjalankan aksi dan log-nya dalam satu transaksi.
pub struct Operator {
    pub actor: Actor,
    context: RequestContext,
    must_confirm: bool,
}

impl Operator {
    pub async fn from(auth: &Auth<User>, request: &Request) -> laravel::Result<Self> {
        let confirmed_at = request.session()?.get(CONFIRMED_AT);
        Ok(Self {
            actor: current_actor(auth).await?,
            context: context_from(request),
            must_confirm: needs_confirmation(confirmed_at, unix_now()),
        })
    }

    pub fn is_superadmin(&self) -> bool {
        self.actor.role == "SuperAdmin"
    }

    pub fn entry(&self, action: &str) -> ActivityEntry {
        ActivityEntry::new(Action::new(action).expect("format aksi tetap"))
            .by(self.actor.clone())
            .from_request(self.context.clone())
    }

    /// Gate G7: aksi sensitif butuh login Google yang masih baru dan alasan.
    pub fn check(&self, entry: &ActivityEntry) -> Result<(), ApiResult> {
        if !entry.action.is_sensitive() {
            return Ok(());
        }
        if !entry.has_reason() {
            return Err(ApiResult::fail(vec!["Alasan wajib diisi.".into()]));
        }
        if self.must_confirm {
            return Err(ApiResult::reauth());
        }
        Ok(())
    }

    /// Jalankan `work`, lalu catat `entry`. Kalau salah satunya gagal, keduanya batal.
    pub async fn run(
        &self,
        entry: ActivityEntry,
        work: impl Future<Output = Result<ApiResult, AppError>>,
    ) -> laravel::Result<Json<ApiResult>> {
        if let Err(refusal) = self.check(&entry) {
            return Ok(Json(refusal));
        }
        respond(
            atomic(async {
                let result = work.await?;
                let entry = match (&entry.subject, result.id) {
                    (Some(subject), Some(id)) if subject.id.is_empty() => {
                        let kind = subject.kind.clone();
                        entry.on(&kind, id)
                    }
                    _ => entry,
                };
                write_log(entry).await?;
                Ok(result)
            })
            .await,
        )
    }
}

pub async fn write_log(entry: ActivityEntry) -> Result<(), AppError> {
    record(entry).await.map_err(AppError::system)
}
