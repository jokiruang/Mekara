use super::ports::{
    ChargeRequest, NewOrder, NewRefund, Order, OrderRepository, PaymentGateway, ProviderEvent, Refund, RefundOutcome,
};
use crate::modules::access::application::{AccessRepository, AccessService};
use crate::modules::billing::domain::{OrderStatus, ProviderStatus, check_refund};
use crate::modules::catalog::application::ProductRepository;
use crate::shared::AppError;
use crate::shared::db::atomic;

pub struct BillingService<'a, O, G, A, P> {
    orders: &'a O,
    gateway: &'a G,
    access: &'a A,
    products: &'a P,
}

fn valid_key(key: &str) -> Result<(), AppError> {
    let shape = (16..=64).contains(&key.len()) && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if shape {
        Ok(())
    } else {
        Err(AppError::invalid(
            "Idempotency-Key wajib berisi 16 sampai 64 huruf atau angka.",
        ))
    }
}

fn status_of(order: &Order) -> Result<OrderStatus, AppError> {
    OrderStatus::parse(&order.status).ok_or_else(|| AppError::system("status order tidak dikenal"))
}

impl<'a, O: OrderRepository, G: PaymentGateway, A: AccessRepository, P: ProductRepository>
    BillingService<'a, O, G, A, P>
{
    pub fn new(orders: &'a O, gateway: &'a G, access: &'a A, products: &'a P) -> Self {
        Self {
            orders,
            gateway,
            access,
            products,
        }
    }

    /// Buat order atau pakai yang sudah ada. Klik ganda, kirim ulang, dan dua tab berakhir di order yang sama.
    pub async fn checkout(&self, user_id: u64, product_id: u64, key: &str) -> Result<u64, AppError> {
        valid_key(key)?;
        let order_id = atomic(self.place(user_id, product_id, key)).await?;
        self.ensure_charged(order_id).await?;
        Ok(order_id)
    }

    async fn place(&self, user_id: u64, product_id: u64, key: &str) -> Result<u64, AppError> {
        self.orders.lock_buyer(user_id).await?;
        if let Some(order) = self.orders.by_key(user_id, key).await? {
            return if order.product_id == product_id {
                Ok(order.id)
            } else {
                Err(AppError::invalid(
                    "Idempotency-Key ini sudah dipakai untuk produk lain.",
                ))
            };
        }
        if let Some(order) = self.orders.pending(user_id, product_id).await? {
            if !order.is_overdue {
                return Ok(order.id);
            }
            self.orders.set_status(order.id, OrderStatus::Expired.as_str()).await?;
        }
        let offer = self.products.offer(product_id).await?;
        if !offer.published {
            return Err(AppError::NotFound);
        }
        if offer.price_idr == 0 {
            return Err(AppError::invalid(
                "Produk gratis didapat lewat klaim, bukan pembayaran.",
            ));
        }
        let owned = self.access.owned(user_id).await?;
        if offer.content_ids.iter().any(|id| owned.contains(id)) {
            return Err(AppError::invalid(
                "Kamu sudah punya isi produk ini. Cek My Tryout, atau hubungi Service Center kalau ada yang tidak sesuai.",
            ));
        }
        self.orders
            .insert(&NewOrder {
                user_id,
                product_id,
                product_name: &offer.name,
                product_kind: &offer.kind,
                amount_idr: offer.price_idr,
                content_ids: &offer.content_ids,
                idempotency_key: key,
            })
            .await
    }

    /// Minta QR kalau order belum punya. Nomor invoice yang sama tidak bisa ditagih dua kali di Midtrans.
    pub async fn ensure_charged(&self, order_id: u64) -> Result<(), AppError> {
        let order = self.orders.find(order_id).await?;
        if order.has_charge || order.is_overdue || status_of(&order)? != OrderStatus::Pending {
            return Ok(());
        }
        let charge = self
            .gateway
            .charge(ChargeRequest {
                invoice: &order.invoice,
                amount_idr: order.amount_idr,
                product_name: &order.product_name,
            })
            .await?;
        self.orders.save_charge(order_id, &charge).await
    }

    /// Terapkan kabar dari Midtrans. Baris order dikunci, jadi notifikasi kembar diproses satu per satu.
    pub async fn settle(&self, event: &ProviderEvent) -> Result<&'static str, AppError> {
        atomic(async {
            let Some(id) = self.orders.id_of(&event.invoice).await? else {
                return Ok("unknown_order");
            };
            let order = self.orders.lock(id).await?;
            let outcome = self.apply(&order, event).await?;
            self.orders.log_event(id, event, outcome).await?;
            Ok(outcome)
        })
        .await
    }

    async fn apply(&self, order: &Order, event: &ProviderEvent) -> Result<&'static str, AppError> {
        if event.status == ProviderStatus::Paid && event.amount_idr != Some(order.amount_idr) {
            tracing::error!(invoice = %order.invoice, "nominal dari Midtrans tidak sama dengan order");
            return Ok("amount_mismatch");
        }
        if event.status == ProviderStatus::Refunded {
            return self.apply_refund(order, event.refunded_idr).await;
        }
        match status_of(order)?.next(event.status) {
            Some(OrderStatus::Paid) => {
                self.orders.set_status(order.id, OrderStatus::Paid.as_str()).await?;
                self.orders.set_access(order.id, "processing").await?;
                self.deliver(order).await?;
                Ok("paid")
            }
            Some(status) => {
                self.orders.set_status(order.id, status.as_str()).await?;
                Ok(status.as_str())
            }
            None if order.access_status == "processing" => {
                self.deliver(order).await?;
                Ok("access_retried")
            }
            None => Ok("ignored"),
        }
    }

    /// Kalau akses gagal diberikan, pembayaran tetap tercatat dan akses dicoba lagi oleh penjadwal.
    async fn deliver(&self, order: &Order) -> Result<(), AppError> {
        let access = AccessService::new(self.access);
        let granted = atomic(async {
            access
                .grant_purchase(order.id, order.user_id, order.product_id, &order.content_ids)
                .await?;
            self.orders.set_access(order.id, "granted").await
        })
        .await;
        if let Err(error) = granted {
            tracing::error!(%error, invoice = %order.invoice, "akses pembelian belum bisa diberikan");
        }
        Ok(())
    }

    async fn apply_refund(&self, order: &Order, total: Option<i64>) -> Result<&'static str, AppError> {
        let Some(refund) = self.orders.pending_refund(order.id).await? else {
            return Ok("ignored");
        };
        let expected = order.succeeded_refund_idr + refund.amount_idr;
        if refund.method != "provider" || total.is_some_and(|total| total < expected) {
            return Ok("ignored");
        }
        self.complete_refund(order, &refund).await?;
        Ok("refunded")
    }

    async fn complete_refund(&self, order: &Order, refund: &Refund) -> Result<(), AppError> {
        self.orders.finish_refund(refund.id, true).await?;
        if order.succeeded_refund_idr + refund.amount_idr >= order.amount_idr {
            AccessService::new(self.access)
                .revoke_purchase(order.id, Some(refund.requested_by), "Refund penuh")
                .await?;
            self.orders.set_access(order.id, "revoked").await?;
        }
        Ok(())
    }

    /// Tahap 1 refund: catat niatnya. Dipanggil di dalam transaksi bersama log.
    pub async fn request_refund(&self, request: &NewRefund<'_>) -> Result<u64, AppError> {
        valid_key(request.idempotency_key)?;
        let order = self.orders.lock(request.order_id).await?;
        if let Some(existing) = self.orders.refund_by_key(request.idempotency_key).await? {
            return if existing.order_id == request.order_id && existing.amount_idr == request.amount_idr {
                Ok(existing.id)
            } else {
                Err(AppError::invalid(
                    "Idempotency-Key ini sudah dipakai untuk refund lain.",
                ))
            };
        }
        if self.orders.pending_refund(order.id).await?.is_some() {
            return Err(AppError::invalid("Masih ada refund yang diproses untuk transaksi ini."));
        }
        check_refund(
            status_of(&order)?,
            order.amount_idr,
            order.reserved_refund_idr,
            request.amount_idr,
        )
        .map_err(AppError::invalid)?;
        self.orders.insert_refund(request).await
    }

    /// Tahap 2 refund: jalankan di luar transaksi. Aman diulang karena kunci ke Midtrans selalu sama.
    pub async fn execute_refund(&self, refund_id: u64) -> Result<(), AppError> {
        let refund = self.orders.refund(refund_id).await?;
        if refund.status != "pending" {
            return Ok(());
        }
        let order = self.orders.find(refund.order_id).await?;
        let outcome = if refund.method == "manual" {
            RefundOutcome::Succeeded
        } else {
            self.gateway
                .refund(
                    &order.invoice,
                    &refund.idempotency_key,
                    refund.amount_idr,
                    &refund.reason,
                )
                .await?
        };
        let rejected = match &outcome {
            RefundOutcome::Unknown => {
                return Err(AppError::invalid("Midtrans belum menjawab. Refund akan dicek ulang."));
            }
            RefundOutcome::Rejected(message) => Some(message.clone()),
            RefundOutcome::Succeeded => None,
        };
        atomic(async {
            let order = self.orders.lock(refund.order_id).await?;
            // Webhook bisa lebih dulu menyelesaikan refund ini.
            if self.orders.refund(refund_id).await?.status != "pending" {
                return Ok(());
            }
            if rejected.is_some() {
                self.orders.finish_refund(refund_id, false).await
            } else {
                self.complete_refund(&order, &refund).await
            }
        })
        .await?;
        match rejected {
            Some(message) => Err(AppError::invalid(format!("Refund ditolak Midtrans: {message}"))),
            None => Ok(()),
        }
    }

    /// Cocokkan satu order dengan Midtrans. Dipakai tombol "Cek ke Midtrans", halaman bayar, dan penjadwal.
    pub async fn reconcile(&self, order_id: u64) -> Result<(), AppError> {
        let order = self.orders.find(order_id).await?;
        if let Some(refund) = self.orders.pending_refund(order_id).await? {
            return self.execute_refund(refund.id).await;
        }
        if order.access_status == "processing" {
            return atomic(async {
                let order = self.orders.lock(order_id).await?;
                if order.access_status == "processing" {
                    self.deliver(&order).await?;
                }
                Ok(())
            })
            .await;
        }
        let event = self.gateway.status(&order.invoice).await?;
        if let Some(event) = &event {
            self.settle(event).await?;
        }
        if order.is_overdue && event.is_none_or(|event| event.status == ProviderStatus::Pending) {
            atomic(async {
                let order = self.orders.lock(order_id).await?;
                if status_of(&order)? == OrderStatus::Pending {
                    self.orders.set_status(order_id, OrderStatus::Expired.as_str()).await?;
                }
                Ok::<_, AppError>(())
            })
            .await?;
        }
        Ok(())
    }

    pub async fn reconcile_all(&self) -> Result<(), AppError> {
        for id in self.orders.unsettled().await? {
            if let Err(error) = self.reconcile(id).await {
                tracing::warn!(%error, order_id = id, "rekonsiliasi order gagal");
            }
        }
        Ok(())
    }
}
