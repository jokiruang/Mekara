use laravel::http::client::{self, PendingRequest};
use laravel::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha512};

use crate::backend::billing::application::{Charge, ChargeRequest, PaymentGateway, ProviderEvent, RefundOutcome};
use crate::backend::billing::domain::ProviderStatus;
use crate::config::services::Midtrans;
use crate::shared::AppError;

const EXPIRY_MINUTES: i64 = 15;

pub struct MidtransGateway;

fn server_key() -> Result<String, AppError> {
    laravel::config()
        .section::<Midtrans>()
        .server_key
        .clone()
        .filter(|key| !key.is_empty())
        .ok_or_else(|| AppError::invalid("Pembayaran belum aktif. Coba lagi nanti."))
}

fn base_url() -> &'static str {
    if laravel::config().section::<Midtrans>().production {
        "https://api.midtrans.com"
    } else {
        "https://api.sandbox.midtrans.com"
    }
}

fn api() -> Result<PendingRequest, AppError> {
    Ok(client::base_url(base_url())
        .basic_auth(server_key()?, "")
        .accept_json()
        .timeout(10.seconds()))
}

fn text<'a>(body: &'a Value, key: &str) -> &'a str {
    body[key].as_str().unwrap_or_default()
}

/// Nominal Midtrans berbentuk "275000.00".
fn rupiah(value: &Value) -> Option<i64> {
    let text = value.as_str().map_or_else(|| value.to_string(), str::to_string);
    let (whole, cents) = text.split_once('.').unwrap_or((&text, "0"));
    cents.chars().all(|c| c == '0').then(|| whole.parse().ok()).flatten()
}

fn to_event(body: Value) -> ProviderEvent {
    ProviderEvent {
        invoice: text(&body, "order_id").to_string(),
        status: ProviderStatus::from_midtrans(text(&body, "transaction_status"), body["fraud_status"].as_str()),
        raw_status: text(&body, "transaction_status").chars().take(30).collect(),
        amount_idr: rupiah(&body["gross_amount"]),
        refunded_idr: rupiah(&body["refund_amount"]),
        payload: body,
    }
}

/// Signature = SHA512(order_id + status_code + gross_amount + server key). `None` berarti bukan dari Midtrans.
pub fn verify_notification(body: Value) -> Result<Option<ProviderEvent>, AppError> {
    let key = server_key()?;
    let source = [
        text(&body, "order_id"),
        text(&body, "status_code"),
        text(&body, "gross_amount"),
        &key,
    ]
    .concat();
    let expected: String = Sha512::digest(source.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if same(expected.as_bytes(), text(&body, "signature_key").as_bytes()) {
        Ok(Some(to_event(body)))
    } else {
        Ok(None)
    }
}

/// Perbandingan dengan waktu tetap, supaya signature tidak bisa ditebak lewat selisih waktu.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |diff, (x, y)| diff | (x ^ y)) == 0
}

fn qr_url(body: &Value) -> Option<String> {
    let actions = body["actions"].as_array()?;
    ["generate-qr-code-v2", "generate-qr-code"].iter().find_map(|name| {
        let action = actions.iter().find(|action| action["name"] == *name)?;
        action["url"].as_str().map(str::to_string)
    })
}

impl PaymentGateway for MidtransGateway {
    async fn charge(&self, request: ChargeRequest<'_>) -> Result<Charge, AppError> {
        let name: String = request.product_name.chars().take(50).collect();
        let body: Value = api()?
            .post("/v2/charge")
            .json(json!({
                "payment_type": "qris",
                "transaction_details": { "order_id": request.invoice, "gross_amount": request.amount_idr },
                "item_details": [{ "id": request.invoice, "price": request.amount_idr, "quantity": 1, "name": name }],
                "qris": { "acquirer": "gopay" },
                "custom_expiry": { "expiry_duration": EXPIRY_MINUTES, "unit": "minute" },
            }))
            .await
            .map_err(unreachable)?
            .json()
            .map_err(unreachable)?;
        if text(&body, "status_code") == "201"
            && let Some(qr_url) = qr_url(&body)
        {
            return Ok(Charge {
                reference: text(&body, "transaction_id").to_string(),
                qr_url,
            });
        }
        // 406: tagihan ini sudah pernah dibuat, tapi jawabannya tidak sampai ke kita.
        if text(&body, "status_code") == "406"
            && let Some(event) = self.status(request.invoice).await?
            && event.status == ProviderStatus::Pending
        {
            let reference = text(&event.payload, "transaction_id").to_string();
            return Ok(Charge {
                qr_url: format!("{}/v2/qris/{reference}/qr-code", base_url()),
                reference,
            });
        }
        tracing::error!(
            code = text(&body, "status_code"),
            message = text(&body, "status_message"),
            invoice = request.invoice,
            "Midtrans menolak pembuatan QRIS"
        );
        Err(AppError::invalid(
            "Pembayaran belum bisa dibuat. Coba lagi beberapa saat.",
        ))
    }

    async fn status(&self, invoice: &str) -> Result<Option<ProviderEvent>, AppError> {
        let body: Value = api()?
            .get(format!("/v2/{invoice}/status"))
            .await
            .map_err(unreachable)?
            .json()
            .map_err(unreachable)?;
        match text(&body, "status_code") {
            "404" => Ok(None),
            "200" | "201" | "202" | "407" if text(&body, "order_id") == invoice => Ok(Some(to_event(body))),
            code => {
                tracing::error!(code, invoice, "status Midtrans tidak bisa dibaca");
                Err(AppError::invalid("Status dari Midtrans tidak bisa dibaca."))
            }
        }
    }

    async fn refund(&self, invoice: &str, key: &str, amount_idr: i64, reason: &str) -> Result<RefundOutcome, AppError> {
        let reason: String = reason.chars().take(255).collect();
        let response = api()?
            .post(format!("/v2/{invoice}/refund"))
            .json(json!({ "refund_key": key, "amount": amount_idr, "reason": reason }))
            .await;
        let Ok(response) = response else {
            return Ok(RefundOutcome::Unknown);
        };
        let Ok(body) = response.json::<Value>() else {
            return Ok(RefundOutcome::Unknown);
        };
        let refunded = matches!(text(&body, "transaction_status"), "refund" | "partial_refund");
        Ok(match text(&body, "status_code") {
            "200" if refunded => RefundOutcome::Succeeded,
            // Kunci ini sudah pernah diterima, jadi kepastiannya diambil dari status transaksi.
            "406" => match self.status(invoice).await {
                Ok(Some(event)) if event.status == ProviderStatus::Refunded => RefundOutcome::Succeeded,
                _ => RefundOutcome::Unknown,
            },
            "202" | "400" | "401" | "402" | "404" | "412" | "414" => {
                RefundOutcome::Rejected(text(&body, "status_message").to_string())
            }
            _ => RefundOutcome::Unknown,
        })
    }
}

fn unreachable(error: impl std::fmt::Display) -> AppError {
    tracing::error!(%error, "Midtrans tidak bisa dihubungi");
    AppError::invalid("Midtrans tidak bisa dihubungi. Coba lagi beberapa saat.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nominal_midtrans_dibaca_tanpa_pembulatan() {
        assert_eq!(rupiah(&json!("275000.00")), Some(275_000));
        assert_eq!(rupiah(&json!(7000)), Some(7000));
        assert_eq!(rupiah(&json!("7000.50")), None);
        assert_eq!(rupiah(&Value::Null), None);
    }
}
