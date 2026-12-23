use std::collections::HashMap;

use laravel::auth::Auth;
use laravel::http::Download;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::backend::accounts::application::{MemberFilter, MemberRepository};
use crate::backend::accounts::http::Operator;
use crate::backend::accounts::infrastructure::PgMemberRepository;
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::analytics::infrastructure::{Cell, to_csv, to_xlsx};
use crate::backend::billing::application::{OrderFilter, OrderRepository};
use crate::backend::billing::infrastructure::PgOrderRepository;
use crate::shared::AppError;
use crate::shared::http::{ApiResult, body, or_abort};

const MAX_ROWS: i64 = 50_000;
const PENDING: &str = "pending_export";

#[derive(Serialize, Deserialize)]
struct ExportInput {
    kind: String,
    format: String,
    #[serde(default)]
    reason: String,
    #[serde(default)]
    filters: HashMap<String, String>,
}

/// Setelah alasan dicatat, sesi ini boleh mengunduh satu kali. Berkasnya tidak pernah disimpan di server.
pub async fn request(auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let input: ExportInput = body(&request)?;
    let entry = operator
        .entry("data.export")
        .on("export", &input.kind)
        .because(&input.reason)
        .with("format", &input.format)
        .with("filter", json!(input.filters));
    operator
        .run(entry, async {
            let known = matches!(input.kind.as_str(), "transactions" | "users")
                && matches!(input.format.as_str(), "xlsx" | "csv");
            if !known {
                return Err(AppError::invalid("Jenis export tidak dikenal."));
            }
            let token = laravel::str::uuid().to_string();
            let spec = serde_json::to_string(&(&token, &input)).map_err(AppError::system)?;
            request.session()?.put(PENDING, spec);
            ApiResult::data(json!({ "url": format!("/admin/superadmin/api/exports/{token}") }))
        })
        .await
}

pub async fn download(Params(token): Params<String>, request: Request) -> laravel::Result<Download> {
    let spec = request.session()?.pull::<String>(PENDING).or_abort(404)?;
    let (expected, input): (String, ExportInput) = serde_json::from_str(&spec)?;
    laravel::abort_unless(expected == token, 404)?;
    let (headers, rows) = or_abort(if input.kind == "users" {
        users(&input.filters).await
    } else {
        transactions(&input.filters).await
    })?;
    let name = format!(
        "mekara-{}-{}.{}",
        input.kind,
        laravel::now().strftime("%Y%m%d-%H%M"),
        input.format
    );
    let spreadsheet = input.format == "xlsx";
    // Menyusun puluhan ribu baris tidak boleh menahan request lain.
    let bytes = tokio::task::spawn_blocking(move || {
        if spreadsheet {
            to_xlsx(headers, &rows)
        } else {
            Ok(to_csv(headers, &rows))
        }
    })
    .await
    .map_err(AppError::system);
    Ok(Download::new(name, or_abort(bytes.and_then(|bytes| bytes))?))
}

type Table = (&'static [&'static str], Vec<Vec<Cell>>);

fn text(filters: &HashMap<String, String>, key: &str) -> String {
    filters.get(key).cloned().unwrap_or_default()
}

fn day(filters: &HashMap<String, String>, key: &str) -> Result<String, AppError> {
    let value = text(filters, key);
    if value.is_empty() || value.parse::<Date>().is_ok() {
        Ok(value)
    } else {
        Err(AppError::invalid("Tanggal tidak sesuai."))
    }
}

async fn transactions(filters: &HashMap<String, String>) -> Result<Table, AppError> {
    let filter = OrderFilter {
        q: text(filters, "q"),
        product: text(filters, "product"),
        status: text(filters, "status"),
        from: day(filters, "from")?,
        to: day(filters, "to")?,
        page: 1,
        limit: MAX_ROWS,
    };
    let rows = PgOrderRepository
        .list(&filter)
        .await?
        .items
        .iter()
        .map(|o| {
            vec![
                o.invoice.as_str().into(),
                o.created_at.as_str().into(),
                o.paid_at.as_deref().into(),
                o.user_name.as_str().into(),
                o.user_email.as_str().into(),
                o.product_name.as_str().into(),
                o.amount_idr.into(),
                o.refunded_idr.into(),
                o.fee_idr.into(),
                o.status.as_str().into(),
                o.access_status.as_str().into(),
                o.provider_reference.as_deref().into(),
            ]
        })
        .collect();
    let headers = &[
        "Invoice",
        "Dibuat",
        "Dibayar",
        "Nama",
        "Email",
        "Produk",
        "Nominal",
        "Refund",
        "Biaya",
        "Status",
        "Akses",
        "Referensi Midtrans",
    ];
    Ok((headers, rows))
}

async fn users(filters: &HashMap<String, String>) -> Result<Table, AppError> {
    let filter = MemberFilter {
        q: text(filters, "q"),
        source: text(filters, "source"),
        status: text(filters, "status"),
        page: 1,
        limit: MAX_ROWS,
    };
    let rows = PgMemberRepository
        .students(&filter)
        .await?
        .items
        .iter()
        .map(|u| {
            vec![
                u.code.as_str().into(),
                u.name.as_str().into(),
                u.email.as_str().into(),
                u.school.as_deref().into(),
                u.domicile.as_deref().into(),
                u.source.as_deref().into(),
                u.status.as_str().into(),
                u.registered_at.as_str().into(),
            ]
        })
        .collect();
    Ok((
        &[
            "Kode",
            "Nama",
            "Email",
            "Sekolah",
            "Domisili",
            "Sumber",
            "Status",
            "Terdaftar",
        ],
        rows,
    ))
}
