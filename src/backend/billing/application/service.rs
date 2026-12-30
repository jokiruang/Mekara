use super::ports::{ChargeRequest, NewOrder, NewRefund, Order, OrderRepository, PaymentGateway, ProviderEvent};
use crate::backend::access::application::{AccessRepository, AccessService};
use crate::backend::billing::domain::{OrderStatus, ProviderStatus, check_refund};
use crate::backend::catalog::application::ProductRepository;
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
                payable_minutes: self.gateway.payable_minutes(),
            })
            .await
    }

    /// Minta tagihan ke DOKU kalau order belum punya.
    pub async fn ensure_charged(&self, order_id: u64) -> Result<(), AppError> {
        let order = self.orders.find(order_id).await?;
        if order.has_charge || order.is_overdue || status_of(&order)? != OrderStatus::Pending {
            return Ok(());
        }
        let charge = self
            .gateway
            .charge(ChargeRequest {
                order_id,
                invoice: &order.invoice,
                amount_idr: order.amount_idr,
                expires_at: order.expires_at,
            })
            .await?;
        self.orders.save_charge(order_id, &charge).await
    }

    /// Terapkan kabar dari DOKU. Baris order dikunci, jadi notifikasi kembar diproses satu per satu.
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
            tracing::error!(invoice = %order.invoice, "nominal dari DOKU tidak sama dengan order");
            return Ok("amount_mismatch");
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

    /// Catat uang yang sudah dikembalikan. API refund DOKU hanya mendukung sebagian bank dan dompet digital,
    /// jadi uangnya dikembalikan di luar aplikasi dan di sini hanya dicatat. Dipanggil di dalam transaksi bersama log.
    pub async fn record_refund(&self, request: &NewRefund<'_>) -> Result<(), AppError> {
        valid_key(request.idempotency_key)?;
        if request.reference.is_empty() {
            return Err(AppError::invalid("Nomor bukti pengembalian uang wajib diisi."));
        }
        let order = self.orders.lock(request.order_id).await?;
        if let Some(existing) = self.orders.refund_by_key(request.idempotency_key).await? {
            return if existing.order_id == request.order_id && existing.amount_idr == request.amount_idr {
                Ok(())
            } else {
                Err(AppError::invalid(
                    "Idempotency-Key ini sudah dipakai untuk refund lain.",
                ))
            };
        }
        check_refund(
            status_of(&order)?,
            order.amount_idr,
            order.reserved_refund_idr,
            request.amount_idr,
        )
        .map_err(AppError::invalid)?;
        self.orders.insert_refund(request).await?;
        if order.succeeded_refund_idr + request.amount_idr >= order.amount_idr {
            AccessService::new(self.access)
                .revoke_purchase(order.id, Some(request.by), "Refund penuh")
                .await?;
            self.orders.set_access(order.id, "revoked").await?;
        }
        Ok(())
    }

    /// Cocokkan satu order dengan DOKU. Dipakai tombol "Cek ke DOKU", halaman bayar, dan penjadwal.
    pub async fn reconcile(&self, order_id: u64) -> Result<(), AppError> {
        let order = self.orders.find(order_id).await?;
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
        let event = if order.has_charge {
            let reference = order.provider_reference.as_deref();
            self.gateway.status(&order.invoice, reference).await?
        } else {
            None
        };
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
