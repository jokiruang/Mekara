mod support;

use aws_lc_rs::encoding::{AsDer, Pkcs8V1Der};
use aws_lc_rs::rsa::KeySize;
use aws_lc_rs::signature::{KeyPair, RSA_PKCS1_2048_8192_SHA256, RsaKeyPair, UnparsedPublicKey};
use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use hmac::{Hmac, KeyInit, Mac};
use laravel::db;
use laravel::http::client;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use sha2::{Digest, Sha256, Sha512};
use std::sync::LazyLock;
use support::{internal_session, product, ready_content, student, user_with_role};

const CLIENT_ID: &str = "BRN-uji";
const SECRET_KEY: &str = "SK-uji";
const TOKEN: &str = "api-sandbox.doku.com/authorization/v1/access-token/b2b";
const GENERATE: &str = "api-sandbox.doku.com/snap-adapter/b2b/v1.0/qr/qr-mpm-generate";
const QUERY: &str = "api-sandbox.doku.com/snap-adapter/b2b/v1.0/qr/qr-mpm-query";

static KEY: LazyLock<RsaKeyPair> = LazyLock::new(|| RsaKeyPair::generate(KeySize::Rsa2048).unwrap());

const CHECKOUT: &str = "api-sandbox.doku.com/checkout/v1/payment";
const STATUS: &str = "api-sandbox.doku.com/orders/v1/status/*";

/// Tanpa kredensial QRIS, seperti server yang QRIS-nya belum disetujui.
fn with_checkout() -> Application {
    app::testing::configure()
        .with_env("DOKU_MODE", "checkout")
        .with_env("DOKU_CLIENT_ID", CLIENT_ID)
        .with_env("DOKU_SECRET_KEY", SECRET_KEY)
        .with_env("DOKU_MERCHANT_ID", "")
        .with_env("DOKU_PRIVATE_KEY", "")
        .with_env("DOKU_PRODUCTION", "false")
        .create()
}

fn with_doku() -> Application {
    app::testing::configure()
        .with_env("DOKU_CLIENT_ID", CLIENT_ID)
        .with_env("DOKU_SECRET_KEY", SECRET_KEY)
        .with_env("DOKU_MODE", "qris")
        .with_env("DOKU_MERCHANT_ID", "4321")
        .with_env("DOKU_POSTAL_CODE", "65145")
        .with_env(
            "DOKU_PRIVATE_KEY",
            BASE64.encode(AsDer::<Pkcs8V1Der>::as_der(&*KEY).unwrap().as_ref()),
        )
        .with_env("DOKU_PRODUCTION", "false")
        .create()
}

fn granted() -> serde_json::Value {
    json!({ "responseCode": "2007300", "accessToken": "token-uji", "tokenType": "Bearer", "expiresIn": 900 })
}

fn charged() -> serde_json::Value {
    json!({ "responseCode": "2004700", "referenceNo": "doku-ref-1", "qrContent": "00020101021226" })
}

fn queried(status: &'static str) -> impl Fn(&client::Request) -> serde_json::Value + Send + Sync + 'static {
    move |request| {
        json!({
            "responseCode": "2005100", "latestTransactionStatus": status,
            "originalPartnerReferenceNo": request.data()["originalPartnerReferenceNo"],
            "amount": { "value": "7000.00", "currency": "IDR" },
        })
    }
}

fn transaction(invoice: &str, status: &str, amount: f64) -> serde_json::Value {
    json!({
        "order": { "invoice_number": invoice, "amount": amount },
        "transaction": { "status": status },
    })
}

/// Ditulis ulang dari dokumentasi DOKU, tidak memakai kode aplikasi, supaya kesalahan format ikut ketahuan.
fn signature(request_id: &str, timestamp: &str, target: &str, body: Option<&[u8]>) -> String {
    let digest = body.map_or(String::new(), |body| {
        format!("\nDigest:{}", BASE64.encode(Sha256::digest(body)))
    });
    let source = format!(
        "Client-Id:{CLIENT_ID}\nRequest-Id:{request_id}\nRequest-Timestamp:{timestamp}\nRequest-Target:{target}{digest}"
    );
    let mac = Hmac::<Sha256>::new_from_slice(SECRET_KEY.as_bytes())
        .unwrap()
        .chain_update(source);
    format!("HMACSHA256={}", BASE64.encode(mac.finalize().into_bytes()))
}

async fn notify(app: &Application, payload: serde_json::Value) -> TestResponse {
    let (id, at) = ("req-1", "2026-12-29T08:00:00Z");
    let signature = signature(id, at, "/webhooks/doku", Some(payload.to_string().as_bytes()));
    app.post("/webhooks/doku")
        .json(payload)
        .header("Client-Id", CLIENT_ID)
        .header("Request-Id", id)
        .header("Request-Timestamp", at)
        .header("Signature", &signature)
        .await
}

async fn invoice() -> String {
    db::query!("SELECT invoice FROM orders ORDER BY id DESC LIMIT 1")
        .scalar::<String>()
        .await
        .unwrap()
        .unwrap()
}

async fn count(table: &str) -> i64 {
    match table {
        "orders" => db::query!("SELECT count(*) FROM orders").scalar::<i64>().await,
        "active" => {
            db::query!("SELECT count(*) FROM entitlements WHERE revoked_at IS NULL")
                .scalar::<i64>()
                .await
        }
        _ => db::query!("SELECT count(*) FROM refunds").scalar::<i64>().await,
    }
    .unwrap()
    .unwrap()
}

#[laravel::test(app = with_doku)]
async fn checkout_dan_webhook_berulang_tidak_menggandakan_apa_pun(app: Application) {
    let http = client::fake()
        .with(TOKEN, granted())
        .with(GENERATE, charged())
        .prevent_stray_requests();
    let buyer = student().await;
    let contents = [
        ready_content("latihan", &["pu"]).await,
        ready_content("latihan", &["pu"]).await,
    ];
    let product = product(7000, &contents).await;

    // Kunci sama (klik ganda), lalu kunci lain (tab kedua): semuanya satu order dan satu tagihan.
    for key in ["kunci-idempoten-1", "kunci-idempoten-1", "kunci-idempoten-2"] {
        let response = app
            .post("/api/checkout")
            .json(json!({ "product_id": product }))
            .header("Idempotency-Key", key)
            .acting_as(&buyer)
            .await;
        response.assert_ok();
        assert_eq!(response.json()["ok"], true);
    }
    assert_eq!(count("orders").await, 1);
    // Satu token dan satu QRIS.
    http.assert_sent_count(2);

    let invoice = invoice().await;
    http.assert_sent(|request| {
        let header = |name| request.header(name).unwrap();
        request.url().ends_with("/access-token/b2b")
            && UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, KEY.public_key())
                .verify(
                    format!("{CLIENT_ID}|{}", header("X-TIMESTAMP")).as_bytes(),
                    &BASE64.decode(header("X-SIGNATURE")).unwrap(),
                )
                .is_ok()
    });
    http.assert_sent(|request| {
        let header = |name| request.header(name).unwrap_or_default();
        let digest: String = Sha256::digest(request.body())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let source = format!(
            "POST:/snap-adapter/b2b/v1.0/qr/qr-mpm-generate:token-uji:{digest}:{}",
            header("X-TIMESTAMP")
        );
        let mac = Hmac::<Sha512>::new_from_slice(SECRET_KEY.as_bytes())
            .unwrap()
            .chain_update(source);
        let data = request.data();
        header("X-SIGNATURE") == BASE64.encode(mac.finalize().into_bytes())
            && header("Authorization") == "Bearer token-uji"
            && header("X-PARTNER-ID") == CLIENT_ID
            && header("CHANNEL-ID") == "H2H"
            && data["partnerReferenceNo"] == invoice
            && data["amount"] == json!({ "value": "7000.00", "currency": "IDR" })
            && data["merchantId"] == "4321"
            && data["validityPeriod"].as_str().unwrap().ends_with("+07:00")
    });

    // Percobaan bayar yang gagal tidak menutup pesanan, karena siswa masih bisa membayar QR yang sama.
    let failed = notify(&app, transaction(&invoice, "FAILED", 7000.0)).await;
    assert_eq!(failed.json()["outcome"], "ignored");
    app.assert_database_has("orders", json!({ "status": "pending" })).await;
    // Dokumentasi DOKU tidak pasti soal nomor mana yang dikirim balik, jadi dua-duanya harus dikenali.
    for (number, expected) in [("doku-ref-1", "paid"), (&invoice, "ignored"), (&invoice, "ignored")] {
        let response = notify(&app, transaction(number, "SUCCESS", 7000.0)).await;
        response.assert_ok();
        assert_eq!(response.json()["outcome"], expected);
    }
    assert_eq!(count("active").await, 2);

    // Notifikasi basi tidak membatalkan pembayaran.
    notify(&app, transaction(&invoice, "EXPIRED", 7000.0)).await.assert_ok();
    app.assert_database_has("orders", json!({ "status": "paid", "access_status": "granted" }))
        .await;

    // Isi produk sudah dimiliki, jadi tidak bisa dibeli lagi.
    let again = app
        .post("/api/checkout")
        .json(json!({ "product_id": product }))
        .header("Idempotency-Key", "kunci-idempoten-3")
        .acting_as(&buyer)
        .await;
    assert_eq!(again.json()["ok"], false);
    assert_eq!(count("orders").await, 1);
}

#[laravel::test(app = with_doku)]
async fn webhook_palsu_dan_nominal_salah_tidak_memberi_akses(app: Application) {
    let _http = client::fake()
        .with(TOKEN, granted())
        .with(GENERATE, charged())
        .prevent_stray_requests();
    let buyer = student().await;
    let product = product(7000, &[ready_content("latihan", &["pu"]).await]).await;
    app.post("/api/checkout")
        .json(json!({ "product_id": product }))
        .header("Idempotency-Key", "kunci-idempoten-1")
        .acting_as(&buyer)
        .await
        .assert_ok();
    let invoice = invoice().await;

    app.post("/webhooks/doku")
        .json(transaction(&invoice, "SUCCESS", 7000.0))
        .header("Client-Id", CLIENT_ID)
        .header("Request-Id", "req-1")
        .header("Request-Timestamp", "2026-12-29T08:00:00Z")
        .header("Signature", "HMACSHA256=cGFsc3U=")
        .await
        .assert_status(403);

    let wrong = notify(&app, transaction(&invoice, "SUCCESS", 1.0)).await;
    assert_eq!(wrong.json()["outcome"], "amount_mismatch");
    app.assert_database_has("orders", json!({ "status": "pending" })).await;
    assert_eq!(count("active").await, 0);
}

#[laravel::test(app = with_doku)]
async fn refund_penuh_mencabut_akses_dan_tidak_bisa_ganda(app: Application) {
    let _http = client::fake()
        .with(TOKEN, granted())
        .with(GENERATE, charged())
        .prevent_stray_requests();
    let buyer = student().await;
    let product = product(7000, &[ready_content("latihan", &["pu"]).await]).await;
    app.post("/api/checkout")
        .json(json!({ "product_id": product }))
        .header("Idempotency-Key", "kunci-idempoten-1")
        .acting_as(&buyer)
        .await
        .assert_ok();
    notify(&app, transaction(&invoice().await, "SUCCESS", 7000.0))
        .await
        .assert_ok();
    let order = db::query!("SELECT id FROM orders")
        .scalar::<u64>()
        .await
        .unwrap()
        .unwrap();

    let superadmin = user_with_role("SuperAdmin").await;
    let refund_with =
        async |key: &str, amount: i64, reference: &str, session: serde_json::Value| -> serde_json::Value {
            app.post(format!("/admin/superadmin/api/transactions/{order}/refund").as_str())
                .json(json!({ "amount": amount, "reason": "Salah bayar", "reference": reference }))
                .header("Idempotency-Key", key)
                .acting_as(&superadmin)
                .with_session(session)
                .await
                .json()
        };

    let refund = async |key: &str, amount: i64, session| refund_with(key, amount, "TRF-1", session).await;

    let mut stale = internal_session();
    stale["internal_confirmed_at"] = json!(support::now() - 1000);
    assert_eq!(refund("kunci-refund-00001", 7000, stale).await["reauth"], true);

    // Uangnya dikembalikan di luar aplikasi, jadi tanpa nomor bukti tidak dicatat.
    assert_eq!(
        refund_with("kunci-refund-00001", 7000, " ", internal_session()).await["ok"],
        false
    );
    assert_eq!(
        refund("kunci-refund-00001", 7001, internal_session()).await["ok"],
        false
    );
    assert_eq!(refund("kunci-refund-00002", 7000, internal_session()).await["ok"], true);
    assert_eq!(refund("kunci-refund-00002", 7000, internal_session()).await["ok"], true);
    assert_eq!(
        refund("kunci-refund-00003", 7000, internal_session()).await["ok"],
        false
    );
    assert_eq!(count("refunds").await, 1);
    assert_eq!(count("active").await, 0);
    app.assert_database_has("orders", json!({ "status": "paid", "access_status": "revoked" }))
        .await;

    let admin = user_with_role("admin").await;
    app.get("/admin/superadmin/transactions")
        .acting_as(&admin)
        .with_session(internal_session())
        .await
        .assert_status(403);
    app.get("/admin/superadmin/transactions?status=refunded")
        .acting_as(&superadmin)
        .with_session(internal_session())
        .await
        .assert_ok();
}

#[laravel::test(app = with_doku)]
async fn siswa_tidak_bisa_melihat_order_orang_lain(app: Application) {
    let _http = client::fake()
        .with(TOKEN, granted())
        .with(GENERATE, charged())
        .prevent_stray_requests();
    let (buyer, stranger) = (student().await, student().await);
    let product = product(7000, &[ready_content("latihan", &["pu"]).await]).await;
    let response = app
        .post("/api/checkout")
        .json(json!({ "product_id": product }))
        .header("Idempotency-Key", "kunci-idempoten-1")
        .acting_as(&buyer)
        .await;
    let id = response.json()["id"].as_u64().unwrap();
    app.get(format!("/orders/{id}").as_str())
        .acting_as(&buyer)
        .await
        .assert_ok();
    // Halaman bayar mengganti seluruh datanya dengan jawaban ini, jadi isinya harus lengkap.
    let polled = app
        .get(format!("/api/orders/{id}").as_str())
        .acting_as(&buyer)
        .await
        .json();
    assert_eq!(polled["id"], id);
    assert_eq!(polled["amount_idr"], 7000);
    assert_eq!(polled["status"], "pending");
    assert!(polled["qr_content"].is_string() && polled["expires_at"].is_string());
    for path in [
        format!("/orders/{id}"),
        format!("/api/orders/{id}"),
        format!("/api/orders/{id}/stream"),
    ] {
        app.get(path.as_str()).acting_as(&stranger).await.assert_status(404);
    }
}

/// Cadangan kalau notifikasi tidak sampai: penjadwal bertanya ke DOKU tanpa menunggu batas waktu bayar habis.
#[laravel::test(app = with_doku)]
async fn pembayaran_terbaca_walau_notifikasi_tidak_sampai(app: Application) {
    let _http = client::fake()
        .with(TOKEN, granted())
        .with(GENERATE, charged())
        .with(QUERY, queried("03"))
        .prevent_stray_requests();
    let buyer = student().await;
    let product = product(7000, &[ready_content("latihan", &["pu"]).await]).await;
    app.post("/api/checkout")
        .json(json!({ "product_id": product }))
        .header("Idempotency-Key", "kunci-idempoten-1")
        .acting_as(&buyer)
        .await
        .assert_ok();
    db::query!("UPDATE orders SET created_at = now() - interval '1 minute'")
        .update()
        .await
        .unwrap();
    let service = app::backend::billing::http::service();

    // Belum dibayar dan belum lewat batas: pesanan tetap menunggu.
    service.reconcile_all().await.unwrap();
    app.assert_database_has("orders", json!({ "status": "pending" })).await;

    let _http = client::fake()
        .with(TOKEN, granted())
        .with(QUERY, queried("00"))
        .prevent_stray_requests();
    service.reconcile_all().await.unwrap();
    app.assert_database_has("orders", json!({ "status": "paid", "access_status": "granted" }))
        .await;
    assert_eq!(count("active").await, 1);
}

#[laravel::test(app = with_doku)]
async fn halaman_bayar_langsung_tahu_saat_lunas(app: Application) {
    let _http = client::fake()
        .with(TOKEN, granted())
        .with(GENERATE, charged())
        .prevent_stray_requests();
    let buyer = student().await;
    let product = product(7000, &[ready_content("latihan", &["pu"]).await]).await;
    let response = app
        .post("/api/checkout")
        .json(json!({ "product_id": product }))
        .header("Idempotency-Key", "kunci-idempoten-1")
        .acting_as(&buyer)
        .await;
    let path = format!("/api/orders/{}/stream", response.json()["id"]);
    let invoice = invoice().await;

    let started = std::time::Instant::now();
    let pay = async {
        laravel::task::sleep(300.milliseconds()).await;
        notify(&app, transaction(&invoice, "SUCCESS", 7000.0)).await.assert_ok();
    };
    let (streamed, ()) = tokio::join!(async { app.get(path.as_str()).acting_as(&buyer).await }, pay);

    // Lebih cepat dari jeda pengecekan 15 detik, jadi memang didorong oleh webhook.
    assert!(started.elapsed().as_secs() < 4);
    let events = streamed.text();
    let (first, last) = (events.find("\"pending\"").unwrap(), events.find("\"paid\"").unwrap());
    assert!(first < last && events.contains("\"granted\"") && events.contains("</stream>"));
}

#[laravel::test(app = with_checkout)]
async fn checkout_doku_mengarahkan_siswa_ke_halaman_bayar(app: Application) {
    let http = client::fake()
        .with(
            CHECKOUT,
            json!({ "message": ["SUCCESS"], "response": { "payment": { "url": "https://sandbox.doku.com/bayar/1" } } }),
        )
        .with(STATUS, |request: &client::Request| {
            let invoice = request.url().rsplit('/').next().unwrap().to_string();
            transaction(&invoice, "PENDING", 7000.0)
        })
        .prevent_stray_requests();
    let buyer = student().await;
    let product = product(7000, &[ready_content("latihan", &["pu"]).await]).await;
    let response = app
        .post("/api/checkout")
        .json(json!({ "product_id": product }))
        .header("Idempotency-Key", "kunci-idempoten-1")
        .acting_as(&buyer)
        .await;
    assert_eq!(response.json()["ok"], true);
    let id = response.json()["id"].as_u64().unwrap();
    let invoice = invoice().await;

    let signed = |request: &client::Request, target: &str, body: Option<&[u8]>| {
        let header = |name| request.header(name).unwrap_or_default();
        header("Client-Id") == CLIENT_ID
            && header("Signature") == signature(header("Request-Id"), header("Request-Timestamp"), target, body)
    };
    http.assert_sent(|request| {
        let data = request.data();
        signed(request, "/checkout/v1/payment", Some(request.body()))
            && data["order"]["invoice_number"] == invoice
            && data["order"]["amount"] == 7000
            && data["order"]["callback_url"]
                .as_str()
                .unwrap()
                .ends_with(&format!("/orders/{id}"))
            && (58..=60).contains(&data["payment"]["payment_due_date"].as_i64().unwrap())
    });

    // Membuka ulang halaman bayar tidak membuat tagihan kedua.
    app.get(format!("/orders/{id}").as_str())
        .acting_as(&buyer)
        .await
        .assert_ok();
    http.assert_sent_count(1);
    let order = app
        .get(format!("/api/orders/{id}").as_str())
        .acting_as(&buyer)
        .await
        .json();
    assert_eq!(order["payment_url"], "https://sandbox.doku.com/bayar/1");
    assert!(order["qr_content"].is_null());

    let service = app::backend::billing::http::service();
    service.reconcile(id).await.unwrap();
    app.assert_database_has("orders", json!({ "status": "pending" })).await;
    http.assert_sent(|request| {
        let target = format!("/orders/v1/status/{invoice}");
        request.url().ends_with(&target) && signed(request, &target, None)
    });

    let paid = notify(&app, transaction(&invoice, "SUCCESS", 7000.0)).await;
    assert_eq!(paid.json()["outcome"], "paid");
    assert_eq!(count("active").await, 1);
}

/// Order yang ditinggal tanpa memilih metode bisa dijawab 404 oleh DOKU, dan tetap harus kedaluwarsa.
#[laravel::test(app = with_checkout)]
async fn checkout_yang_ditinggal_menjadi_kedaluwarsa(app: Application) {
    let _http = client::fake()
        .with(
            CHECKOUT,
            json!({ "response": { "payment": { "url": "https://sandbox.doku.com/bayar/1" } } }),
        )
        .with(STATUS, 404)
        .prevent_stray_requests();
    let buyer = student().await;
    let product = product(7000, &[ready_content("latihan", &["pu"]).await]).await;
    app.post("/api/checkout")
        .json(json!({ "product_id": product }))
        .header("Idempotency-Key", "kunci-idempoten-1")
        .acting_as(&buyer)
        .await
        .assert_ok();
    db::query!("UPDATE orders SET created_at = now() - interval '2 hours', expires_at = now() - interval '1 hour'")
        .update()
        .await
        .unwrap();
    app::backend::billing::http::service().reconcile_all().await.unwrap();
    app.assert_database_has("orders", json!({ "status": "expired" })).await;
}
