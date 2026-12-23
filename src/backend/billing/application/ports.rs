use std::future::Future;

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
    pub qr_url: Option<String>,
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
    pub has_charge: bool,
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
}

#[derive(Debug, Clone, Deserialize)]
pub struct Refund {
    pub id: u64,
    pub order_id: u64,
    pub idempotency_key: String,
    pub amount_idr: i64,
    pub method: String,
    pub reason: String,
    pub status: String,
    pub requested_by: u64,
}

pub struct NewRefund<'a> {
    pub order_id: u64,
    pub idempotency_key: &'a str,
    pub amount_idr: i64,
    pub reason: &'a str,
    /// Nomor bukti transfer. Terisi berarti uang dikembalikan manual, bukan lewat Midtrans.
    pub reference: Option<&'a str>,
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
    fn refund(&self, id: u64) -> impl Future<Output = Result<Refund, AppError>> + Send;
    fn pending_refund(&self, order_id: u64) -> impl Future<Output = Result<Option<Refund>, AppError>> + Send;
    fn finish_refund(&self, id: u64, succeeded: bool) -> impl Future<Output = Result<(), AppError>> + Send;

    /// Order yang perlu ditengok penjadwal: lewat waktu, akses tertunda, atau refund menggantung.
    fn unsettled(&self) -> impl Future<Output = Result<Vec<u64>, AppError>> + Send;
    fn save_fee(&self, invoice: &str, fee_idr: i64, by: u64) -> impl Future<Output = Result<bool, AppError>> + Send;
}

pub struct ChargeRequest<'a> {
    pub invoice: &'a str,
    pub amount_idr: i64,
    pub product_name: &'a str,
}

#[derive(Debug, Clone)]
pub struct Charge {
    pub reference: String,
    pub qr_url: String,
}

/// Kabar dari Midtrans yang asalnya sudah diverifikasi.
#[derive(Debug, Clone)]
pub struct ProviderEvent {
    pub invoice: String,
    pub status: ProviderStatus,
    pub raw_status: String,
    pub amount_idr: Option<i64>,
    pub refunded_idr: Option<i64>,
    pub payload: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RefundOutcome {
    Succeeded,
    Rejected(String),
    /// Tidak ada jawaban pasti. Refund tetap `pending` dan dicek ulang dengan kunci yang sama.
    Unknown,
}

pub trait PaymentGateway: Send + Sync {
    fn charge(&self, request: ChargeRequest<'_>) -> impl Future<Output = Result<Charge, AppError>> + Send;
    /// `None` berarti Midtrans belum mengenal order ini.
    fn status(&self, invoice: &str) -> impl Future<Output = Result<Option<ProviderEvent>, AppError>> + Send;
    fn refund(
        &self,
        invoice: &str,
        key: &str,
        amount_idr: i64,
        reason: &str,
    ) -> impl Future<Output = Result<RefundOutcome, AppError>> + Send;
}
