mod support;

use laravel::testing::prelude::*;
use support::{product, ready_content, student};

#[laravel::test]
async fn paket_favorit_bisa_disimpan_dan_dihapus(app: Application) {
    let siswa = student().await;
    let paket = product(7000, &[ready_content("latihan", &["pu"]).await]).await;
    let path = format!("/api/products/{paket}/favorite");
    for expected in [1, 0] {
        app.post(path.as_str()).acting_as(&siswa).await.assert_ok();
        app.get("/favorites")
            .acting_as(&siswa)
            .await
            .assert_inertia()
            .component("Favorites/Index")
            .has_count("products", expected);
    }
}

#[laravel::test]
async fn pesanan_orang_lain_tidak_terlihat(app: Application) {
    let (pemilik, lain) = (student().await, student().await);
    let paket = product(7000, &[ready_content("latihan", &["pu"]).await]).await;
    let order = laravel::db::query!(
        "INSERT INTO orders (invoice, user_id, product_id, product_name, product_kind, amount_idr, content_ids, idempotency_key, expires_at)
         VALUES ('INV-UJI', {pemilik.id}, {paket}, 'Paket', 'single', 7000, '[]', 'uji', now() + interval '15 minutes') RETURNING id"
    )
    .scalar::<u64>()
    .await
    .unwrap()
    .unwrap();
    laravel::db::query!("INSERT INTO payments (order_id) VALUES ({order})")
        .insert()
        .await
        .unwrap();
    for path in [format!("/orders/{order}"), format!("/api/orders/{order}")] {
        app.get(path.as_str()).acting_as(&pemilik).await.assert_ok();
        app.get(path.as_str()).acting_as(&lain).await.assert_not_found();
    }
}
