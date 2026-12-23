pub const SERIES: [&str; 5] = ["discovery", "practice", "simulation", "focus", "journey"];
const MAX_PRICE: i64 = 10_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProductKind {
    Single,
    Bundle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProductStatus {
    Draft,
    Published,
    Unpublished,
    Archived,
}

impl ProductKind {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "single" => Some(Self::Single),
            "bundle" => Some(Self::Bundle),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Bundle => "bundle",
        }
    }
}

impl ProductStatus {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "draft" => Some(Self::Draft),
            "published" => Some(Self::Published),
            "unpublished" => Some(Self::Unpublished),
            "archived" => Some(Self::Archived),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Published => "published",
            Self::Unpublished => "unpublished",
            Self::Archived => "archived",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Product {
    pub id: Option<u64>,
    pub name: String,
    pub kind: ProductKind,
    pub series: String,
    pub price_idr: i64,
    pub summary: String,
    pub description: String,
    pub banner_path: Option<String>,
    pub status: ProductStatus,
    pub content_ids: Vec<u64>,
}

impl Product {
    /// Masalah yang membuat produk tidak bisa disimpan, bahkan sebagai draft.
    pub fn problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        if self.name.trim().is_empty() || self.name.chars().count() > 150 {
            p.push("Nama produk wajib diisi, maksimal 150 karakter.".to_string());
        }
        if !SERIES.contains(&self.series.as_str()) {
            p.push("Seri produk tidak dikenal.".to_string());
        }
        if !(0..=MAX_PRICE).contains(&self.price_idr) {
            p.push("Harga harus antara Rp0 dan Rp10.000.000.".to_string());
        }
        if self.summary.chars().count() > 300 || self.description.chars().count() > 5000 {
            p.push("Deskripsi terlalu panjang.".to_string());
        }
        if self.kind == ProductKind::Single && self.content_ids.len() > 1 {
            p.push("Produk satuan hanya boleh berisi 1 konten.".to_string());
        }
        if self.status == ProductStatus::Published {
            p.extend(self.publish_problems());
        }
        p
    }

    pub fn publish_problems(&self) -> Vec<String> {
        match self.kind {
            ProductKind::Single if self.content_ids.len() != 1 => {
                vec!["Produk satuan harus berisi tepat 1 konten.".into()]
            }
            ProductKind::Bundle if self.content_ids.len() < 2 => {
                vec!["Produk paket harus berisi minimal 2 konten.".into()]
            }
            _ => vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn product(kind: ProductKind, contents: usize) -> Product {
        Product {
            id: None,
            name: "Practice 01".into(),
            kind,
            series: "practice".into(),
            price_idr: 7000,
            summary: String::new(),
            description: String::new(),
            banner_path: None,
            status: ProductStatus::Draft,
            content_ids: (1..=contents as u64).collect(),
        }
    }

    #[test]
    fn satuan_tepat_satu_konten() {
        assert!(product(ProductKind::Single, 1).publish_problems().is_empty());
        assert!(!product(ProductKind::Single, 0).publish_problems().is_empty());
        assert!(!product(ProductKind::Single, 2).problems().is_empty());
    }

    #[test]
    fn paket_minimal_dua_konten() {
        assert!(product(ProductKind::Bundle, 0).problems().is_empty());
        assert!(!product(ProductKind::Bundle, 1).publish_problems().is_empty());
        assert!(product(ProductKind::Bundle, 2).publish_problems().is_empty());
    }

    #[test]
    fn harga_negatif_ditolak() {
        let mut p = product(ProductKind::Single, 1);
        p.price_idr = -1;
        assert!(!p.problems().is_empty());
    }
}
