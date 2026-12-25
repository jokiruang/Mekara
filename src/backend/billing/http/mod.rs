use laravel::auth::{Auth, Authenticated};
use laravel::head::{self, Head};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::http::sse::EventStream;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::task;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::broadcast::Receiver;

use crate::backend::access::infrastructure::PgAccessRepository;
use crate::backend::accounts::http::Operator;
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::billing::application::{BillingService, NewRefund, OrderFilter, OrderRepository, OrderView};
use crate::backend::billing::infrastructure::{MidtransGateway, PgOrderRepository, order_updates, verify_notification};
use crate::backend::catalog::application::ProductRepository;
use crate::backend::catalog::infrastructure::PgProductRepository;
use crate::shared::http::{ApiResult, body, or_abort, respond};
use crate::shared::{AppError, PER_PAGE};

const PROVIDER_CHECK_SECONDS: i64 = 5;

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
    route
        .get("/transactions", index)
        .with_head(Head::new().title("Transactions"));
    route.post("/api/transactions/{id}/recheck", recheck);
    route.post("/api/transactions/{id}/refund", refund);
    route.post("/api/transactions/fees", import_fees);
}

/// Dipasang di dalam grup siswa yang sudah login.
pub fn student_routes(route: &mut Router) {
    route
        .post("/api/checkout", checkout)
        .middleware(Throttle::per_minute(10).bucket("checkout"));
    route
        .get("/orders", history)
        .with_head(Head::new().title("Riwayat Pembelian"));
    route.get("/orders/{id}", show);
    route
        .get("/api/orders/{id}", status)
        .middleware(Throttle::per_minute(60).bucket("order-status"));
    route
        .get("/api/orders/{id}/stream", stream)
        .middleware(Throttle::per_minute(30).bucket("order-stream"));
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
    head::merge(Head::new().title(&order.invoice));
    Ok(inertia::render("Orders/Show", props! { order }))
}

/// Tombol Cek Status: cadangan kalau stream terputus.
async fn status(Params(id): Params<u64>, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<OrderView>> {
    Ok(Json(or_abort(PgOrderRepository.view(id, user.id).await)?))
}

/// Mendorong perubahan order ke halaman bayar sampai statusnya final. Webhook membangunkan stream ini seketika;
/// selain itu Midtrans ditanya berkala, supaya pembayaran tetap terbaca kalau notifikasinya tidak sampai.
async fn stream(
    Params(id): Params<u64>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<impl IntoResponse> {
    let user_id = user.id;
    // Berlangganan sebelum membaca, supaya perubahan di antaranya tidak terlewat.
    let mut updates = order_updates::subscribe();
    let mut order = or_abort(PgOrderRepository.view(id, user_id).await)?;
    let events = EventStream::channel(async move |sender| {
        loop {
            let done = order.status != "pending" && order.access_status != "processing";
            sender.send(Json(order)).await?;
            if done {
                return Ok(());
            }
            tokio::select! {
                () = changed(&mut updates, id) => {}
                () = task::sleep(PROVIDER_CHECK_SECONDS.seconds()) => {
                    if let Err(error) = service().reconcile(id).await {
                        tracing::warn!(%error, order_id = id, "status pembayaran belum bisa dicek");
                    }
                }
            }
            order = or_abort(PgOrderRepository.view(id, user_id).await)?;
        }
    });
    // Tanpa ini nginx menahan event sampai buffer-nya penuh.
    Ok(events.with_header("X-Accel-Buffering", "no"))
}

async fn changed(updates: &mut Receiver<u64>, id: u64) {
    // `Lagged` dianggap berubah: lebih baik membaca ulang daripada melewatkan pembayaran.
    while updates.recv().await.is_ok_and(|changed| changed != id) {}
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
