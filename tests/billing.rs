mod support;

use laravel::db;
use laravel::http::client;
use laravel::testing::prelude::*;
use sha2::{Digest, Sha512};
use support::{internal_session, product, ready_content, student, user_with_role};

const SERVER_KEY: &str = "SB-Mid-server-uji";

fn with_midtrans() -> Application {
    app::testing::configure()
        .with_env("MIDTRANS_SERVER_KEY", SERVER_KEY)
        .with_env("MIDTRANS_PRODUCTION", "false")
        .create()
}

fn charged() -> serde_json::Value {
    json!({
        "status_code": "201", "transaction_id": "trx-1", "transaction_status": "pending",
        "actions": [{ "name": "generate-qr-code", "method": "GET", "url": "https://api.sandbox.midtrans.com/v2/qris/trx-1/qr-code" }],
    })
}

fn notification(invoice: &str, status: &str, amount: &str) -> serde_json::Value {
    let signature: String = Sha512::digest(format!("{invoice}200{amount}{SERVER_KEY}"))
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    json!({
        "order_id": invoice, "status_code": "200", "gross_amount": amount, "transaction_status": status,
        "fraud_status": "accept", "signature_key": signature,
    })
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

#[laravel::test(app = with_midtrans)]
async fn checkout_dan_webhook_berulang_tidak_menggandakan_apa_pun(app: Application) {
    let http = client::fake().with("*/v2/charge", charged()).prevent_stray_requests();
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
    http.assert_sent_count(1);

    let invoice = invoice().await;
    for expected in ["paid", "ignored", "ignored"] {
        let response = app
            .post("/webhooks/midtrans")
            .json(notification(&invoice, "settlement", "7000.00"))
            .await;
        response.assert_ok();
        assert_eq!(response.json()["outcome"], expected);
    }
    assert_eq!(count("active").await, 2);

    // Notifikasi basi tidak membatalkan pembayaran.
    app.post("/webhooks/midtrans")
        .json(notification(&invoice, "expire", "7000.00"))
        .await
        .assert_ok();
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

#[laravel::test(app = with_midtrans)]
async fn webhook_palsu_dan_nominal_salah_tidak_memberi_akses(app: Application) {
    let _http = client::fake().with("*/v2/charge", charged()).prevent_stray_requests();
    let buyer = student().await;
    let product = product(7000, &[ready_content("latihan", &["pu"]).await]).await;
    app.post("/api/checkout")
        .json(json!({ "product_id": product }))
        .header("Idempotency-Key", "kunci-idempoten-1")
        .acting_as(&buyer)
        .await
        .assert_ok();
    let invoice = invoice().await;

    let mut forged = notification(&invoice, "settlement", "7000.00");
    forged["signature_key"] = json!("0".repeat(128));
    app.post("/webhooks/midtrans").json(forged).await.assert_status(403);

    let wrong = app
        .post("/webhooks/midtrans")
        .json(notification(&invoice, "settlement", "1.00"))
        .await;
    assert_eq!(wrong.json()["outcome"], "amount_mismatch");
    app.assert_database_has("orders", json!({ "status": "pending" })).await;
    assert_eq!(count("active").await, 0);
}

#[laravel::test(app = with_midtrans)]
async fn refund_penuh_mencabut_akses_dan_tidak_bisa_ganda(app: Application) {
    let _http = client::fake()
        .with("*/v2/charge", charged())
        .with(
            "*/refund",
            json!({ "status_code": "200", "transaction_status": "refund" }),
        )
        .prevent_stray_requests();
    let buyer = student().await;
    let product = product(7000, &[ready_content("latihan", &["pu"]).await]).await;
    app.post("/api/checkout")
        .json(json!({ "product_id": product }))
        .header("Idempotency-Key", "kunci-idempoten-1")
        .acting_as(&buyer)
        .await
        .assert_ok();
    app.post("/webhooks/midtrans")
        .json(notification(&invoice().await, "settlement", "7000.00"))
        .await
        .assert_ok();
    let order = db::query!("SELECT id FROM orders")
        .scalar::<u64>()
        .await
        .unwrap()
        .unwrap();

    let superadmin = user_with_role("SuperAdmin").await;
    let refund = async |key: &str, amount: i64, session: serde_json::Value| -> serde_json::Value {
        app.post(format!("/admin/superadmin/api/transactions/{order}/refund").as_str())
            .json(json!({ "amount": amount, "reason": "Salah bayar", "reference": "" }))
            .header("Idempotency-Key", key)
            .acting_as(&superadmin)
            .with_session(session)
            .await
            .json()
    };

    let mut stale = internal_session();
    stale["internal_confirmed_at"] = json!(support::now() - 1000);
    assert_eq!(refund("kunci-refund-00001", 7000, stale).await["reauth"], true);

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

#[laravel::test(app = with_midtrans)]
async fn siswa_tidak_bisa_melihat_order_orang_lain(app: Application) {
    let _http = client::fake().with("*/v2/charge", charged()).prevent_stray_requests();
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
    assert!(polled["qr_url"].is_string() && polled["expires_at"].is_string());
    for path in [
        format!("/orders/{id}"),
        format!("/api/orders/{id}"),
        format!("/api/orders/{id}/stream"),
    ] {
        app.get(path.as_str()).acting_as(&stranger).await.assert_status(404);
    }
}

/// Cadangan kalau notifikasi tidak sampai: penjadwal bertanya ke Midtrans tanpa menunggu batas waktu bayar habis.
#[laravel::test(app = with_midtrans)]
async fn pembayaran_terbaca_walau_notifikasi_tidak_sampai(app: Application) {
    let _http = client::fake()
        .with("*/v2/charge", charged())
        .with("*/status", json!({ "status_code": "404" }))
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
        .with("*/status", notification(&invoice().await, "settlement", "7000.00"))
        .prevent_stray_requests();
    service.reconcile_all().await.unwrap();
    app.assert_database_has("orders", json!({ "status": "paid", "access_status": "granted" }))
        .await;
    assert_eq!(count("active").await, 1);
}

#[laravel::test(app = with_midtrans)]
async fn halaman_bayar_langsung_tahu_saat_lunas(app: Application) {
    let _http = client::fake().with("*/v2/charge", charged()).prevent_stray_requests();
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
        app.post("/webhooks/midtrans")
            .json(notification(&invoice, "settlement", "7000.00"))
            .await
            .assert_ok();
    };
    let (streamed, ()) = tokio::join!(async { app.get(path.as_str()).acting_as(&buyer).await }, pay);

    // Lebih cepat dari jeda pengecekan 5 detik, jadi memang didorong oleh webhook.
    assert!(started.elapsed().as_secs() < 4);
    let events = streamed.text();
    let (first, last) = (events.find("\"pending\"").unwrap(), events.find("\"paid\"").unwrap());
    assert!(first < last && events.contains("\"granted\"") && events.contains("</stream>"));
}
