use std::future::Future;

use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::backend::billing::domain::ProviderStatus;
use crate::shared::{AppError, Page};

#[derive(Debug, Default)]
pub struct OrderFilter {
    pub q: String,
    pub product: String,
    pub status: String,
    pub from: String,
    pub to: String,
    pub page: u32,
    pub limit: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrderListItem {
    pub id: u64,
    pub invoice: String,
    pub user_name: String,
    pub user_email: String,
    pub product_name: String,
    pub amount_idr: i64,
    pub refunded_idr: i64,
    pub fee_idr: Option<i64>,
    pub status: String,
    pub access_status: String,
    pub provider_reference: Option<String>,
    pub created_at: String,
    pub paid_at: Option<String>,
}

/// Order untuk pemiliknya: halaman bayar, riwayat, dan struk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderView {
    pub id: u64,
    pub invoice: String,
    pub product_id: u64,
    pub product_name: String,
    pub amount_idr: i64,
    pub refunded_idr: i64,
    pub status: String,
    pub access_status: String,
    /// Isi QRIS. Gambarnya dibuat di browser.
    pub qr_content: Option<String>,
    /// Halaman bayar DOKU Checkout.
    pub payment_url: Option<String>,
    pub created_at: String,
    pub expires_at: String,
    pub paid_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Order {
    pub id: u64,
    pub invoice: String,
    pub user_id: u64,
    pub product_id: u64,
    pub product_name: String,
    pub amount_idr: i64,
    pub content_ids: Vec<u64>,
    pub status: String,
    pub access_status: String,
    pub is_overdue: bool,
    pub expires_at: Timestamp,
    pub has_charge: bool,
    pub provider_reference: Option<String>,
    /// Refund yang berhasil ditambah yang masih diproses.
    pub reserved_refund_idr: i64,
    pub succeeded_refund_idr: i64,
}

pub struct NewOrder<'a> {
    pub user_id: u64,
    pub product_id: u64,
    pub product_name: &'a str,
    pub product_kind: &'a str,
    pub amount_idr: i64,
    pub content_ids: &'a [u64],
    pub idempotency_key: &'a str,
    pub payable_minutes: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Refund {
    pub id: u64,
    pub order_id: u64,
    pub amount_idr: i64,
}

pub struct NewRefund<'a> {
    pub order_id: u64,
    pub idempotency_key: &'a str,
    pub amount_idr: i64,
    pub reason: &'a str,
    /// Nomor bukti pengembalian uang: transfer manual atau tiket refund DOKU.
    pub reference: &'a str,
    pub by: u64,
}

pub trait OrderRepository: Send + Sync {
    fn list(&self, filter: &OrderFilter) -> impl Future<Output = Result<Page<OrderListItem>, AppError>> + Send;
    fn view(&self, id: u64, user_id: u64) -> impl Future<Output = Result<OrderView, AppError>> + Send;
    fn history(&self, user_id: u64) -> impl Future<Output = Result<Vec<OrderView>, AppError>> + Send;

    /// Checkout satu siswa dijalankan bergantian.
    fn lock_buyer(&self, user_id: u64) -> impl Future<Output = Result<(), AppError>> + Send;
    fn by_key(&self, user_id: u64, key: &str) -> impl Future<Output = Result<Option<Order>, AppError>> + Send;
    fn pending(&self, user_id: u64, product_id: u64) -> impl Future<Output = Result<Option<Order>, AppError>> + Send;
    fn find(&self, id: u64) -> impl Future<Output = Result<Order, AppError>> + Send;
    fn lock(&self, id: u64) -> impl Future<Output = Result<Order, AppError>> + Send;
    /// `invoice` boleh nomor dari kita atau nomor referensi dari DOKU.
    fn id_of(&self, invoice: &str) -> impl Future<Output = Result<Option<u64>, AppError>> + Send;
    fn insert(&self, order: &NewOrder<'_>) -> impl Future<Output = Result<u64, AppError>> + Send;
    fn save_charge(&self, order_id: u64, charge: &Charge) -> impl Future<Output = Result<(), AppError>> + Send;
    fn set_status(&self, order_id: u64, status: &str) -> impl Future<Output = Result<(), AppError>> + Send;
    fn set_access(&self, order_id: u64, status: &str) -> impl Future<Output = Result<(), AppError>> + Send;
    fn log_event(
        &self,
        order_id: u64,
        event: &ProviderEvent,
        outcome: &str,
    ) -> impl Future<Output = Result<(), AppError>> + Send;

    fn refund_by_key(&self, key: &str) -> impl Future<Output = Result<Option<Refund>, AppError>> + Send;
    fn insert_refund(&self, refund: &NewRefund<'_>) -> impl Future<Output = Result<u64, AppError>> + Send;

    /// Order yang perlu ditengok penjadwal: belum dibayar atau akses tertunda.
    fn unsettled(&self) -> impl Future<Output = Result<Vec<u64>, AppError>> + Send;
    fn save_fee(&self, invoice: &str, fee_idr: i64, by: u64) -> impl Future<Output = Result<bool, AppError>> + Send;
}

pub struct ChargeRequest<'a> {
    pub order_id: u64,
    pub invoice: &'a str,
    pub amount_idr: i64,
    pub expires_at: Timestamp,
}

#[derive(Debug, Clone)]
pub enum Charge {
    Qris { reference: String, qr_content: String },
    Checkout { payment_url: String },
}

/// Kabar dari DOKU yang asalnya sudah diverifikasi.
#[derive(Debug, Clone)]
pub struct ProviderEvent {
    pub invoice: String,
    pub status: ProviderStatus,
    pub raw_status: String,
    pub amount_idr: Option<i64>,
    pub payload: Value,
}

pub trait PaymentGateway: Send + Sync {
    /// Lama order baru bisa dibayar.
    fn payable_minutes(&self) -> i32;
    fn charge(&self, request: ChargeRequest<'_>) -> impl Future<Output = Result<Charge, AppError>> + Send;
    /// `reference` hanya dimiliki order QRIS. `None` berarti DOKU belum mengenal order ini.
    fn status(
        &self,
        invoice: &str,
        reference: Option<&str>,
    ) -> impl Future<Output = Result<Option<ProviderEvent>, AppError>> + Send;
}
