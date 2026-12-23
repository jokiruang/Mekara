use laravel::auth::{Auth, Authenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::backend::access::infrastructure::PgAccessRepository;
use crate::backend::accounts::http::Operator;
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::billing::application::{BillingService, NewRefund, OrderFilter, OrderRepository};
use crate::backend::billing::infrastructure::{MidtransGateway, PgOrderRepository, verify_notification};
use crate::backend::catalog::application::ProductRepository;
use crate::backend::catalog::infrastructure::PgProductRepository;
use crate::shared::http::{ApiResult, body, or_abort, respond};
use crate::shared::{AppError, PER_PAGE};

type Billing = BillingService<'static, PgOrderRepository, MidtransGateway, PgAccessRepository, PgProductRepository>;

pub fn service() -> Billing {
    BillingService::new(
        &PgOrderRepository,
        &MidtransGateway,
        &PgAccessRepository,
        &PgProductRepository,
    )
}

/// Dipasang di dalam grup `/admin/superadmin`.
pub fn admin_routes(route: &mut Router) {
    route.get("/transactions", index);
    route.post("/api/transactions/{id}/recheck", recheck);
    route.post("/api/transactions/{id}/refund", refund);
    route.post("/api/transactions/fees", import_fees);
}

/// Dipasang di dalam grup siswa yang sudah login.
pub fn student_routes(route: &mut Router) {
    route
        .post("/api/checkout", checkout)
        .middleware(Throttle::per_minute(10).bucket("checkout"));
    route.get("/orders", history);
    route.get("/orders/{id}", show);
    route
        .get("/api/orders/{id}", status)
        .middleware(Throttle::per_minute(60).bucket("order-status"));
}

/// Tanpa sesi dan CSRF: pengirimnya Midtrans dan dibuktikan lewat signature.
pub fn webhook_routes(route: &mut Router) {
    route
        .post("/webhooks/midtrans", webhook)
        .without_middleware::<PreventRequestForgery>();
}

#[laravel::query]
pub struct TransactionQuery {
    #[default]
    q: String,
    #[default]
    product: String,
    #[default]
    status: String,
    from: Option<laravel::time::civil::Date>,
    to: Option<laravel::time::civil::Date>,
    #[default = 1]
    page: u32,
}

#[derive(Deserialize)]
struct RefundInput {
    amount: i64,
    reason: String,
    #[serde(default)]
    reference: String,
}

#[derive(Deserialize)]
struct FeeRow {
    invoice: String,
    fee: i64,
}

#[derive(Deserialize)]
struct FeeInput {
    rows: Vec<FeeRow>,
}

#[derive(Deserialize)]
struct CheckoutInput {
    product_id: u64,
}

async fn index(Query(query): Query<TransactionQuery>) -> laravel::Result<Page> {
    let day = |date: Option<laravel::time::civil::Date>| date.map(|d| d.to_string()).unwrap_or_default();
    let filter = OrderFilter {
        q: query.q,
        product: query.product,
        status: query.status,
        from: day(query.from),
        to: day(query.to),
        page: query.page,
        limit: PER_PAGE,
    };
    let filters = json!({
        "q": filter.q, "product": filter.product, "status": filter.status, "from": filter.from, "to": filter.to,
    });
    let transactions = or_abort(PgOrderRepository.list(&filter).await)?;
    let products = or_abort(PgProductRepository.options().await)?;
    Ok(inertia::render(
        "Admin/Transactions/Index",
        props! { transactions, filters, products },
    ))
}

async fn recheck(Params(id): Params<u64>) -> laravel::Result<Json<ApiResult>> {
    respond(service().reconcile(id).await.map(|()| ApiResult::ok(id)))
}

async fn refund(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let key = request.header("idempotency-key").unwrap_or_default().to_string();
    let input: RefundInput = body(&request)?;
    let reference = Some(input.reference.trim()).filter(|reference| !reference.is_empty());
    let entry = operator
        .entry("payment.refund")
        .on("order", id)
        .because(&input.reason)
        .with("nominal", input.amount)
        .with("metode", if reference.is_some() { "manual" } else { "midtrans" });
    let Json(requested) = operator
        .run(entry, async {
            let refund_id = service()
                .request_refund(&NewRefund {
                    order_id: id,
                    idempotency_key: &key,
                    amount_idr: input.amount,
                    reason: input.reason.trim(),
                    reference,
                    by: operator.actor.id,
                })
                .await?;
            Ok(ApiResult::ok(refund_id))
        })
        .await?;
    let (true, Some(refund_id)) = (requested.ok, requested.id) else {
        return Ok(Json(requested));
    };
    respond(service().execute_refund(refund_id).await.map(|()| ApiResult::ok(id)))
}

async fn import_fees(auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let FeeInput { rows } = body(&request)?;
    let entry = operator.entry("payment.fee_import").with("baris", rows.len());
    operator
        .run(entry, async {
            if rows.is_empty() || rows.len() > 5000 {
                return Err(AppError::invalid("Isi file harus 1 sampai 5.000 baris."));
            }
            let mut problems = Vec::new();
            for row in &rows {
                let saved = row.fee >= 0
                    && PgOrderRepository
                        .save_fee(row.invoice.trim(), row.fee, operator.actor.id)
                        .await?;
                if !saved {
                    problems.push(format!(
                        "{}: transaksi lunas tidak ditemukan atau biayanya salah.",
                        row.invoice
                    ));
                }
            }
            if problems.is_empty() {
                Ok(ApiResult::ok(0))
            } else {
                problems.truncate(20);
                Err(AppError::Invalid(problems))
            }
        })
        .await
}

async fn checkout(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let CheckoutInput { product_id } = body(&request)?;
    let key = request.header("idempotency-key").unwrap_or_default();
    respond(service().checkout(user.id, product_id, key).await.map(ApiResult::ok))
}

async fn history(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let orders = or_abort(PgOrderRepository.history(user.id).await)?;
    Ok(inertia::render("Orders/Index", props! { orders }))
}

async fn show(Params(id): Params<u64>, Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let mut order = or_abort(PgOrderRepository.view(id, user.id).await)?;
    // Tagihan yang sempat gagal dibuat dicoba lagi saat halaman bayar dibuka.
    if order.status == "pending" && order.qr_url.is_none() && service().ensure_charged(id).await.is_ok() {
        order = or_abort(PgOrderRepository.view(id, user.id).await)?;
    }
    Ok(inertia::render("Orders/Show", props! { order }))
}

/// Dipanggil halaman bayar secara berkala. Hanya membaca database; status datang dari webhook dan penjadwal.
async fn status(Params(id): Params<u64>, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let order = or_abort(PgOrderRepository.view(id, user.id).await)?;
    Ok(Json(
        json!({ "status": order.status, "access_status": order.access_status }),
    ))
}

async fn webhook(request: Request) -> laravel::Result<Json<Value>> {
    let payload: Value = body(&request)?;
    let Some(event) = or_abort(verify_notification(payload))? else {
        tracing::warn!(ip = %request.ip(), "notifikasi Midtrans dengan signature salah");
        laravel::abort!(403);
    };
    let outcome = or_abort(service().settle(&event).await)?;
    Ok(Json(json!({ "outcome": outcome })))
}
