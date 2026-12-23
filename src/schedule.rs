use laravel::schedule::{self, Schedule};

use crate::backend::{access, billing, exam};
use crate::shared::http::or_abort;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .call(exam::http::tidy)
        .name("exam-tidy")
        .every_minute()
        .without_overlapping();
    schedule
        .call(reconcile_orders)
        .name("billing-reconcile")
        .every_minute()
        .without_overlapping();
    schedule
        .call(access::infrastructure::purge_old_proofs)
        .name("claim-proof-purge")
        .daily_at("03:00");
}

async fn reconcile_orders() -> laravel::Result<()> {
    or_abort(billing::http::service().reconcile_all().await)
}
