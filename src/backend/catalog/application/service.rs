use super::ports::ProductRepository;
use crate::backend::catalog::domain::{Product, ProductStatus};
use crate::shared::AppError;

pub struct CatalogService<'a, R> {
    repo: &'a R,
}

impl<'a, R: ProductRepository> CatalogService<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        Self { repo }
    }

    pub async fn save(&self, mut product: Product, by: u64) -> Result<u64, AppError> {
        product.content_ids.dedup();
        let Some(id) = product.id else {
            product.status = ProductStatus::Draft;
            self.check(&product).await?;
            return self.repo.insert(&product, by).await;
        };
        let before = self.repo.lock(id).await?;
        if before.status == ProductStatus::Archived {
            return Err(AppError::invalid("Produk yang diarsipkan tidak bisa diubah."));
        }
        if before.content_ids != product.content_ids && self.repo.is_sold(id).await? {
            return Err(AppError::invalid(
                "Isi produk tidak bisa diubah karena sudah punya pesanan atau klaim.",
            ));
        }
        product.status = before.status;
        self.check(&product).await?;
        self.repo.update(&product).await?;
        Ok(id)
    }

    async fn check(&self, product: &Product) -> Result<(), AppError> {
        let mut problems = product.problems();
        problems.extend(self.repo.unavailable(&product.content_ids, product.id).await?);
        if problems.is_empty() {
            Ok(())
        } else {
            Err(AppError::Invalid(problems))
        }
    }

    pub async fn publish(&self, id: u64) -> Result<(), AppError> {
        let mut product = self.repo.lock(id).await?;
        if product.status == ProductStatus::Archived {
            return Err(AppError::invalid("Produk yang diarsipkan tidak bisa diterbitkan."));
        }
        product.status = ProductStatus::Published;
        self.check(&product).await?;
        self.repo.set_status(id, ProductStatus::Published).await
    }

    pub async fn unpublish(&self, id: u64) -> Result<(), AppError> {
        if self.repo.lock(id).await?.status != ProductStatus::Published {
            return Err(AppError::invalid("Produk ini tidak sedang terbit."));
        }
        self.repo.set_status(id, ProductStatus::Unpublished).await
    }

    pub async fn archive(&self, id: u64) -> Result<(), AppError> {
        self.repo.lock(id).await?;
        self.repo.set_status(id, ProductStatus::Archived).await
    }

    /// Tidak langsung dijual lagi. Superadmin menerbitkannya sendiri setelah isinya dicek.
    pub async fn unarchive(&self, id: u64) -> Result<(), AppError> {
        if self.repo.lock(id).await?.status != ProductStatus::Archived {
            return Err(AppError::invalid("Produk ini tidak sedang diarsipkan."));
        }
        self.repo.set_status(id, ProductStatus::Unpublished).await
    }

    /// Isinya tidak ikut disalin karena satu konten hanya boleh ada di satu produk.
    pub async fn duplicate(&self, id: u64, by: u64) -> Result<u64, AppError> {
        let source = self.repo.lock(id).await?;
        let name: String = source.name.chars().take(140).collect();
        let copy = Product {
            id: None,
            name: format!("{name} (salinan)"),
            status: ProductStatus::Draft,
            content_ids: vec![],
            ..source
        };
        self.repo.insert(&copy, by).await
    }
}
