use serde::{Deserialize, Serialize};

pub const PER_PAGE: i64 = 20;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
}

impl<T> Page<T> {
    pub fn offset(page: u32) -> i64 {
        (i64::from(page.clamp(1, 100_000)) - 1) * PER_PAGE
    }
}
