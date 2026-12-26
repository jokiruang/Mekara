use std::future::Future;

use serde::{Deserialize, Serialize};

use crate::backend::catalog::domain::{Product, ProductStatus};
use crate::shared::{AppError, Page};

#[derive(Debug, Default)]
pub struct ProductFilter {
    pub q: String,
    pub kind: String,
    pub series: String,
    pub status: String,
    pub page: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProductListItem {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub kind: String,
    pub series: String,
    pub price_idr: i64,
    pub status: String,
    pub item_count: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemView {
    pub content_id: u64,
    pub code: String,
    pub title: String,
    pub category: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProductDetail {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub kind: String,
    pub series: String,
    pub price_idr: i64,
    pub summary: String,
    pub description: String,
    pub banner_path: Option<String>,
    pub status: String,
    pub items: Vec<ItemView>,
}

/// Isi produk pada satu saat. Order dan klaim menyimpannya sebagai snapshot.
#[derive(Debug, Clone, Deserialize)]
pub struct Offer {
    pub product_id: u64,
    pub name: String,
    pub kind: String,
    pub price_idr: i64,
    pub published: bool,
    pub content_ids: Vec<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StoreItem {
    pub content_id: u64,
    pub title: String,
    pub category: String,
    pub subtests: Vec<String>,
    pub question_count: i64,
    pub duration_minutes: i64,
}

/// Produk terbit seperti yang dilihat pengunjung.
#[derive(Debug, Deserialize)]
pub struct StoreProduct {
    pub id: u64,
    pub name: String,
    pub kind: String,
    pub series: String,
    pub price_idr: i64,
    pub summary: String,
    pub description: String,
    pub banner_path: Option<String>,
    /// Waktu ISO 8601 lengkap dengan zona, dipakai sitemap.
    pub updated_at: String,
    pub items: Vec<StoreItem>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

pub trait ProductRepository: Send + Sync {
    fn list(&self, filter: &ProductFilter) -> impl Future<Output = Result<Page<ProductListItem>, AppError>> + Send;
    fn detail(&self, id: u64) -> impl Future<Output = Result<ProductDetail, AppError>> + Send;
    fn lock(&self, id: u64) -> impl Future<Output = Result<Product, AppError>> + Send;
    fn insert(&self, product: &Product, by: u64) -> impl Future<Output = Result<u64, AppError>> + Send;
    fn update(&self, product: &Product) -> impl Future<Output = Result<(), AppError>> + Send;
    fn set_status(&self, id: u64, status: ProductStatus) -> impl Future<Output = Result<(), AppError>> + Send;
    fn is_sold(&self, id: u64) -> impl Future<Output = Result<bool, AppError>> + Send;
    /// Konten dari daftar yang belum Siap atau sudah masuk produk lain.
    fn unavailable(
        &self,
        content_ids: &[u64],
        product_id: Option<u64>,
    ) -> impl Future<Output = Result<Vec<String>, AppError>> + Send;
    fn available(
        &self,
        q: &str,
        product_id: Option<u64>,
    ) -> impl Future<Output = Result<Vec<ItemView>, AppError>> + Send;
    fn offer(&self, id: u64) -> impl Future<Output = Result<Offer, AppError>> + Send;
    fn storefront(&self, id: Option<u64>) -> impl Future<Output = Result<Vec<StoreProduct>, AppError>> + Send;
    fn options(&self) -> impl Future<Output = Result<Vec<SelectOption>, AppError>> + Send;
    fn favorites(&self, user_id: u64) -> impl Future<Output = Result<Vec<u64>, AppError>> + Send;
    /// Mengembalikan `true` bila produk sekarang menjadi favorit.
    fn toggle_favorite(&self, user_id: u64, product_id: u64) -> impl Future<Output = Result<bool, AppError>> + Send;
}
