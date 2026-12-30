use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{RSA_PKCS1_SHA256, RsaKeyPair};
use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use hmac::{Hmac, KeyInit, Mac};
use laravel::cache;
use laravel::http::client::{self, Response};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};
use sha2::{Digest, Sha256, Sha512};

use crate::backend::billing::application::{Charge, ChargeRequest, PaymentGateway, ProviderEvent};
use crate::backend::billing::domain::ProviderStatus;
use crate::config::services::{Doku, DokuMode};
use crate::seo;
use crate::shared::AppError;

pub const WEBHOOK_PATH: &str = "/webhooks/doku";
const TOKEN_PATH: &str = "/authorization/v1/access-token/b2b";
const GENERATE_PATH: &str = "/snap-adapter/b2b/v1.0/qr/qr-mpm-generate";
const QUERY_PATH: &str = "/snap-adapter/b2b/v1.0/qr/qr-mpm-query";
const CHECKOUT_PATH: &str = "/checkout/v1/payment";
const STATUS_PATH: &str = "/orders/v1/status";
/// Token DOKU berlaku 15 menit. Disimpan lebih singkat supaya tidak habis di tengah permintaan.
const TOKEN_MINUTES: i64 = 13;

pub struct DokuGateway;

fn config() -> Doku {
    laravel::config().section::<Doku>().clone()
}

fn filled(value: &Option<String>) -> Result<&str, AppError> {
    value
        .as_deref()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::invalid("Pembayaran belum aktif. Coba lagi nanti."))
}

fn base_url(config: &Doku) -> &'static str {
    if config.production {
        "https://api.doku.com"
    } else {
        "https://api-sandbox.doku.com"
    }
}

/// Kunci PKCS#8 dalam base64. Baris BEGIN dan END dari file PEM boleh ikut.
fn private_key(encoded: &str) -> Result<RsaKeyPair, AppError> {
    let base64: String = encoded
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .flat_map(str::split_whitespace)
        .collect();
    BASE64
        .decode(base64)
        .ok()
        .and_then(|der| RsaKeyPair::from_pkcs8(&der).ok())
        .ok_or_else(|| AppError::system("DOKU_PRIVATE_KEY bukan kunci RSA PKCS#8 yang sah"))
}

/// SHA256withRSA, hanya untuk meminta token.
fn sign_with_rsa(key: &RsaKeyPair, source: &str) -> Result<String, AppError> {
    let mut signature = vec![0; key.public_modulus_len()];
    key.sign(
        &RSA_PKCS1_SHA256,
        &SystemRandom::new(),
        source.as_bytes(),
        &mut signature,
    )
    .map_err(|_| AppError::system("permintaan token DOKU tidak bisa ditandatangani"))?;
    Ok(BASE64.encode(signature))
}

fn utc_now() -> String {
    laravel::now().timestamp().strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn token_key(config: &Doku) -> Result<String, AppError> {
    Ok(format!("doku:token:{}", filled(&config.client_id)?))
}

async fn token(config: &Doku) -> Result<String, AppError> {
    let cache_key = token_key(config)?;
    if let Some(token) = cache::get::<String>(&cache_key).await? {
        return Ok(token);
    }
    let client_id = filled(&config.client_id)?;
    let timestamp = utc_now();
    let signature = sign_with_rsa(
        &private_key(filled(&config.private_key)?)?,
        &format!("{client_id}|{timestamp}"),
    )?;
    let response = client::post(format!("{}{TOKEN_PATH}", base_url(config)))
        .header("X-CLIENT-KEY", client_id)
        .header("X-TIMESTAMP", &timestamp)
        .header("X-SIGNATURE", &signature)
        .json(json!({ "grantType": "client_credentials" }))
        .timeout(10.seconds())
        .await
        .map_err(unreachable)?;
    let reply: Value = response.json().unwrap_or_default();
    let Some(token) = reply["accessToken"].as_str().filter(|_| response.successful()) else {
        log_refusal(&response, "", "DOKU menolak permintaan token");
        return Err(AppError::invalid("DOKU menolak kredensial Mekara."));
    };
    cache::put(&cache_key, token, TOKEN_MINUTES.minutes()).await?;
    Ok(token.to_string())
}

/// HMAC-SHA512 dari METHOD:path:token:sha256(body):waktu.
fn sign_snap(secret_key: &str, path: &str, token: &str, body: &str, timestamp: &str) -> String {
    let digest: String = Sha256::digest(body).iter().map(|byte| format!("{byte:02x}")).collect();
    let mac = Hmac::<Sha512>::new_from_slice(secret_key.as_bytes())
        .expect("HMAC menerima kunci sepanjang apa pun")
        .chain_update(format!("POST:{path}:{token}:{digest}:{timestamp}"));
    BASE64.encode(mac.finalize().into_bytes())
}

fn jakarta(time: Timestamp) -> Result<String, AppError> {
    let local = time.in_tz("Asia/Jakarta").map_err(AppError::system)?;
    Ok(local.strftime("%Y-%m-%dT%H:%M:%S%:z").to_string())
}

async fn send(config: &Doku, path: &str, body: Value) -> Result<Response, AppError> {
    let token = token(config).await?;
    let now = laravel::now().timestamp();
    let (timestamp, body) = (jakarta(now)?, body.to_string());
    let signature = sign_snap(filled(&config.secret_key)?, path, &token, &body, &timestamp);
    let response = client::post(format!("{}{path}", base_url(config)))
        .token(&token)
        .header("X-PARTNER-ID", filled(&config.client_id)?)
        // Harus angka dan unik dalam satu hari.
        .header("X-EXTERNAL-ID", now.as_nanosecond().to_string())
        .header("X-TIMESTAMP", &timestamp)
        .header("X-SIGNATURE", &signature)
        .header("CHANNEL-ID", "H2H")
        .accept_json()
        // Dikirim sebagai teks jadi, karena signature dihitung dari byte yang persis sama.
        .body(body, "application/json")
        .timeout(10.seconds())
        .await
        .map_err(unreachable)?;
    if response.status() == 401 {
        // Token bisa dicabut lebih awal. Percobaan berikutnya meminta yang baru.
        cache::forget(&token_key(config)?).await?;
    }
    Ok(response)
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

/// Nominal DOKU bisa berupa 20000, 20000.00, atau "20000.00".
fn rupiah(value: &Value) -> Option<i64> {
    let text = value.as_str().map_or_else(|| value.to_string(), str::to_string);
    let (whole, cents) = text.split_once('.').unwrap_or((&text, "0"));
    cents.chars().all(|c| c == '0').then(|| whole.parse().ok()).flatten()
}

/// Signature format DOKU sendiri, bukan SNAP. Dipakai Checkout dan semua notifikasi, termasuk notifikasi QRIS SNAP.
fn doku_mac(
    secret_key: &str,
    client_id: &str,
    request_id: &str,
    timestamp: &str,
    target: &str,
    body: Option<&[u8]>,
) -> Hmac<Sha256> {
    let mut source = format!(
        "Client-Id:{client_id}\nRequest-Id:{request_id}\nRequest-Timestamp:{timestamp}\nRequest-Target:{target}"
    );
    if let Some(body) = body {
        source += &format!("\nDigest:{}", BASE64.encode(Sha256::digest(body)));
    }
    Hmac::<Sha256>::new_from_slice(secret_key.as_bytes())
        .expect("HMAC menerima kunci sepanjang apa pun")
        .chain_update(source)
}

/// POST kalau ada `body`, GET kalau tidak.
async fn send_doku(config: &Doku, path: &str, body: Option<Value>) -> Result<Response, AppError> {
    let client_id = filled(&config.client_id)?;
    let (request_id, timestamp) = (laravel::str::uuid().to_string(), utc_now());
    let body = body.map(|body| body.to_string());
    let mac = doku_mac(
        filled(&config.secret_key)?,
        client_id,
        &request_id,
        &timestamp,
        path,
        body.as_deref().map(str::as_bytes),
    );
    let url = format!("{}{path}", base_url(config));
    let request = match body {
        Some(body) => client::post(url).body(body, "application/json"),
        None => client::get(url),
    };
    request
        .header("Client-Id", client_id)
        .header("Request-Id", &request_id)
        .header("Request-Timestamp", &timestamp)
        .header(
            "Signature",
            format!("HMACSHA256={}", BASE64.encode(mac.finalize().into_bytes())),
        )
        .accept_json()
        .timeout(10.seconds())
        .await
        .map_err(unreachable)
}

/// Notifikasi dan cek status Checkout memakai susunan yang sama.
fn event(payload: Value) -> ProviderEvent {
    let status = text(&payload["transaction"], "status");
    ProviderEvent {
        invoice: text(&payload["order"], "invoice_number").to_string(),
        status: ProviderStatus::from_notification(status),
        raw_status: status.chars().take(30).collect(),
        amount_idr: rupiah(&payload["order"]["amount"]),
        payload,
    }
}

/// `None` berarti signature-nya salah, jadi bukan dari DOKU.
pub fn verify_notification(request: &Request) -> Result<Option<ProviderEvent>, AppError> {
    let config = config();
    let header = |name| request.header(name).unwrap_or_default();
    let body = request.content().map_or(&[][..], |content| &content[..]);
    let mac = doku_mac(
        filled(&config.secret_key)?,
        header("client-id"),
        header("request-id"),
        header("request-timestamp"),
        WEBHOOK_PATH,
        Some(body),
    );
    // `verify_slice` membandingkan dengan waktu tetap, supaya signature tidak bisa ditebak lewat selisih waktu.
    let genuine = header("signature")
        .strip_prefix("HMACSHA256=")
        .and_then(|code| BASE64.decode(code).ok())
        .is_some_and(|code| mac.verify_slice(&code).is_ok());
    if !genuine {
        return Ok(None);
    }
    let body = serde_json::from_slice(body).map_err(|_| AppError::invalid("Isi notifikasi bukan JSON."))?;
    Ok(Some(event(body)))
}

fn log_refusal(response: &Response, invoice: &str, message: &str) {
    let detail: String = response.text().chars().take(500).collect();
    tracing::error!(status = %response.status(), %detail, invoice, "{message}");
}

/// Jawaban sukses DOKU yang isinya tidak lengkap juga dianggap penolakan.
fn refused(response: &Response, invoice: &str, message: &str) -> AppError {
    log_refusal(response, invoice, message);
    AppError::invalid("Pembayaran belum bisa dibuat. Coba lagi beberapa saat.")
}

async fn charge_qris(config: &Doku, request: ChargeRequest<'_>) -> Result<Charge, AppError> {
    let body = json!({
        "partnerReferenceNo": request.invoice,
        "amount": { "value": format!("{}.00", request.amount_idr), "currency": "IDR" },
        "merchantId": filled(&config.merchant_id)?,
        "terminalId": config.terminal_id,
        "validityPeriod": jakarta(request.expires_at)?,
        // feeType 1: tanpa tip.
        "additionalInfo": { "postalCode": filled(&config.postal_code)?, "feeType": "1" },
    });
    let response = send(config, GENERATE_PATH, body).await?;
    let reply: Value = response.json().unwrap_or_default();
    if response.successful()
        && let (Some(qr_content), Some(reference)) = (reply["qrContent"].as_str(), reply["referenceNo"].as_str())
    {
        return Ok(Charge::Qris {
            reference: reference.to_string(),
            qr_content: qr_content.to_string(),
        });
    }
    Err(refused(&response, request.invoice, "DOKU menolak pembuatan QRIS"))
}

async fn charge_checkout(config: &Doku, request: ChargeRequest<'_>) -> Result<Charge, AppError> {
    let seconds_left = request.expires_at.as_second() - laravel::now().timestamp().as_second();
    let back = seo::absolute(&format!("/orders/{}", request.order_id));
    // Metode bayar sengaja tidak disebut, supaya QRIS muncul sendiri begitu aktif di dashboard DOKU.
    let body = json!({
        "order": {
            "amount": request.amount_idr,
            "invoice_number": request.invoice,
            "callback_url": back,
            "callback_url_result": back,
            "auto_redirect": true,
        },
        "payment": { "payment_due_date": (seconds_left / 60).max(1) },
    });
    let response = send_doku(config, CHECKOUT_PATH, Some(body)).await?;
    let reply: Value = response.json().unwrap_or_default();
    match reply["response"]["payment"]["url"].as_str() {
        Some(url) if response.successful() && url.starts_with("https://") => Ok(Charge::Checkout {
            payment_url: url.to_string(),
        }),
        _ => Err(refused(&response, request.invoice, "DOKU menolak pembuatan Checkout")),
    }
}

async fn qris_status(config: &Doku, invoice: &str, reference: &str) -> Result<Option<ProviderEvent>, AppError> {
    let body = json!({
        "originalReferenceNo": reference,
        "originalPartnerReferenceNo": invoice,
        "serviceCode": "47",
        "merchantId": filled(&config.merchant_id)?,
    });
    let response = send(config, QUERY_PATH, body).await?;
    if response.status() == 404 {
        return Ok(None);
    }
    let reply: Value = response.json().unwrap_or_default();
    if response.successful() && text(&reply, "originalPartnerReferenceNo") == invoice {
        let status = text(&reply, "latestTransactionStatus");
        return Ok(Some(ProviderEvent {
            invoice: invoice.to_string(),
            status: ProviderStatus::from_query(status),
            raw_status: status.chars().take(30).collect(),
            amount_idr: rupiah(&reply["amount"]["value"]),
            payload: reply,
        }));
    }
    log_refusal(&response, invoice, "status DOKU tidak bisa dibaca");
    Err(AppError::invalid("Status dari DOKU tidak bisa dibaca."))
}

async fn checkout_status(config: &Doku, invoice: &str) -> Result<Option<ProviderEvent>, AppError> {
    let response = send_doku(config, &format!("{STATUS_PATH}/{invoice}"), None).await?;
    // Akun lama dijawab 404 selama siswa belum memilih metode bayar.
    if response.status() == 404 {
        return Ok(None);
    }
    let event = event(response.json().unwrap_or_default());
    if response.successful() && event.invoice == invoice {
        return Ok(Some(event));
    }
    log_refusal(&response, invoice, "status DOKU tidak bisa dibaca");
    Err(AppError::invalid("Status dari DOKU tidak bisa dibaca."))
}

impl PaymentGateway for DokuGateway {
    fn payable_minutes(&self) -> i32 {
        match config().mode {
            // Siswa perlu waktu untuk memilih metode, membuka m-banking, atau pergi ke minimarket.
            DokuMode::Checkout => 60,
            DokuMode::Qris => 15,
        }
    }

    async fn charge(&self, request: ChargeRequest<'_>) -> Result<Charge, AppError> {
        let config = config();
        match config.mode {
            DokuMode::Checkout => charge_checkout(&config, request).await,
            DokuMode::Qris => charge_qris(&config, request).await,
        }
    }

    async fn status(&self, invoice: &str, reference: Option<&str>) -> Result<Option<ProviderEvent>, AppError> {
        match reference {
            Some(reference) => qris_status(&config(), invoice, reference).await,
            None => checkout_status(&config(), invoice).await,
        }
    }
}

fn unreachable(error: impl std::fmt::Display) -> AppError {
    tracing::error!(%error, "DOKU tidak bisa dihubungi");
    AppError::invalid("DOKU tidak bisa dihubungi. Coba lagi beberapa saat.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nominal_doku_dibaca_tanpa_pembulatan() {
        assert_eq!(rupiah(&json!("275000.00")), Some(275_000));
        assert_eq!(rupiah(&json!(20000.00)), Some(20_000));
        assert_eq!(rupiah(&json!(7000)), Some(7000));
        assert_eq!(rupiah(&json!("7000.50")), None);
        assert_eq!(rupiah(&Value::Null), None);
    }

    #[test]
    fn waktu_dikirim_dalam_wib() {
        let time: Timestamp = "2026-12-29T17:05:00.123Z".parse().unwrap();
        assert_eq!(jakarta(time).unwrap(), "2026-12-30T00:05:00+07:00");
    }

    #[test]
    fn kunci_yang_rusak_ditolak() {
        assert!(private_key("bukan kunci").is_err());
    }
}
