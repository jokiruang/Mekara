use laravel::db;
use serde_json::Value;

use crate::backend::catalog::application::{
    ItemView, Offer, ProductDetail, ProductFilter, ProductListItem, ProductRepository, SelectOption, StoreProduct,
};
use crate::backend::catalog::domain::{Product, ProductKind, ProductStatus};
use crate::shared::db::{decode, decode_page, like, next_code};
use crate::shared::{AppError, PER_PAGE, Page};

pub struct PgProductRepository;

async fn write_items(product_id: u64, content_ids: &[u64]) -> Result<(), AppError> {
    db::query!("DELETE FROM product_items WHERE product_id = {product_id}")
        .delete()
        .await?;
    for (position, content_id) in content_ids.iter().enumerate() {
        let (position, content_id) = (position as i32, *content_id);
        db::query!(
            "INSERT INTO product_items (product_id, content_id, position)
             VALUES ({product_id}, {content_id}, {position})"
        )
        .insert()
        .await
        .map_err(|error| {
            // Dua request bersamaan: unique index yang memutuskan siapa yang dapat kontennya.
            if db::is_unique_violation(&error) {
                AppError::invalid("Salah satu konten baru saja dimasukkan ke produk lain.")
            } else {
                error.into()
            }
        })?;
    }
    Ok(())
}

impl ProductRepository for PgProductRepository {
    async fn list(&self, filter: &ProductFilter) -> Result<Page<ProductListItem>, AppError> {
        let (q, pattern) = (filter.q.trim(), like(&filter.q));
        let (kind, series, status) = (&filter.kind, &filter.series, &filter.status);
        let offset = Page::<()>::offset(filter.page);
        let rows = db::query!(
            "WITH matched AS (
                SELECT p.id, p.code, p.name, p.kind, p.series, p.price_idr, p.status FROM products p
                WHERE ({q}::text = '' OR p.name ILIKE {pattern} OR p.code ILIKE {pattern})
                    AND ({kind}::text = '' OR p.kind = {kind})
                    AND ({series}::text = '' OR p.series = {series})
                    AND ({status}::text = '' OR p.status = {status})
            )
            SELECT json_build_object(
                'total', (SELECT count(*) FROM matched),
                'items', COALESCE((SELECT json_agg(t) FROM (
                    SELECT m.*, (SELECT count(*) FROM product_items i WHERE i.product_id = m.id) AS item_count
                    FROM matched m ORDER BY m.id DESC LIMIT {PER_PAGE} OFFSET {offset}) t), '[]'))"
        )
        .scalar::<Value>()
        .await?;
        decode_page(rows, filter.page)
    }

    async fn detail(&self, id: u64) -> Result<ProductDetail, AppError> {
        let row = db::query!(
            "SELECT json_build_object('id', p.id, 'code', p.code, 'name', p.name, 'kind', p.kind, 'series', p.series,
                'price_idr', p.price_idr, 'summary', p.summary, 'description', p.description,
                'banner_path', p.banner_path, 'status', p.status,
                'items', COALESCE((
                    SELECT json_agg(json_build_object('content_id', c.id, 'code', c.code, 'title', c.title,
                        'category', CASE WHEN c.kind = 'subtest' THEN 'subtes' ELSE c.mode END) ORDER BY i.position)
                    FROM product_items i JOIN contents c ON c.id = i.content_id WHERE i.product_id = p.id), '[]'))
             FROM products p WHERE p.id = {id}"
        )
        .scalar::<Value>()
        .await?
        .ok_or(AppError::NotFound)?;
        decode(Some(row))
    }

    async fn lock(&self, id: u64) -> Result<Product, AppError> {
        db::query!("SELECT id FROM products WHERE id = {id} FOR UPDATE")
            .scalar::<u64>()
            .await?
            .ok_or(AppError::NotFound)?;
        let detail = self.detail(id).await?;
        let corrupt = || AppError::system("produk berisi nilai yang tidak dikenal");
        Ok(Product {
            id: Some(id),
            name: detail.name,
            kind: ProductKind::parse(&detail.kind).ok_or_else(corrupt)?,
            series: detail.series,
            price_idr: detail.price_idr,
            summary: detail.summary,
            description: detail.description,
            banner_path: detail.banner_path,
            status: ProductStatus::parse(&detail.status).ok_or_else(corrupt)?,
            content_ids: detail.items.iter().map(|item| item.content_id).collect(),
        })
    }

    async fn insert(&self, product: &Product, by: u64) -> Result<u64, AppError> {
        let code = next_code(&format!("PRD-{:02}", laravel::now().year() % 100)).await?;
        let p = product;
        let (name, kind, series, price) = (p.name.trim(), p.kind.as_str(), &p.series, p.price_idr);
        let (summary, description, banner) = (&p.summary, &p.description, &p.banner_path);
        let id = db::query!(
            "INSERT INTO products (code, name, kind, series, price_idr, summary, description, banner_path, created_by)
             VALUES ({code}, {name}, {kind}, {series}, {price}, {summary}, {description}, {banner}, {by}) RETURNING id"
        )
        .scalar::<u64>()
        .await?
        .ok_or_else(|| AppError::system("produk tidak terbuat"))?;
        write_items(id, &p.content_ids).await?;
        Ok(id)
    }

    async fn update(&self, product: &Product) -> Result<(), AppError> {
        let p = product;
        let id = p.id.ok_or(AppError::NotFound)?;
        let (name, kind, series, price) = (p.name.trim(), p.kind.as_str(), &p.series, p.price_idr);
        let (summary, description, banner) = (&p.summary, &p.description, &p.banner_path);
        db::query!(
            "UPDATE products SET name = {name}, kind = {kind}, series = {series}, price_idr = {price},
                summary = {summary}, description = {description}, banner_path = {banner}, updated_at = now()
             WHERE id = {id}"
        )
        .update()
        .await?;
        write_items(id, &p.content_ids).await
    }

    async fn set_status(&self, id: u64, status: ProductStatus) -> Result<(), AppError> {
        let status = status.as_str();
        db::query!("UPDATE products SET status = {status}, updated_at = now() WHERE id = {id}")
            .update()
            .await?;
        Ok(())
    }

    async fn is_sold(&self, id: u64) -> Result<bool, AppError> {
        Ok(db::query!(
            "SELECT EXISTS (SELECT 1 FROM orders WHERE product_id = {id})
                OR EXISTS (SELECT 1 FROM free_trial_claims WHERE product_id = {id})
                OR EXISTS (SELECT 1 FROM entitlements WHERE product_id = {id})"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(true))
    }

    async fn unavailable(&self, content_ids: &[u64], product_id: Option<u64>) -> Result<Vec<String>, AppError> {
        if content_ids.is_empty() {
            return Ok(vec![]);
        }
        let ids = content_ids.to_vec();
        let count = ids.len() as i64;
        let rows = db::query!(
            "SELECT json_build_object('found', count(*), 'problems', COALESCE(json_agg(
                CASE WHEN c.status <> 'ready' THEN c.title || ' belum Siap.'
                     ELSE c.title || ' sudah ada di produk lain.' END)
                FILTER (WHERE c.status <> 'ready' OR i.product_id <> COALESCE({product_id}::bigint, 0)), '[]'))
             FROM contents c LEFT JOIN product_items i ON i.content_id = c.id WHERE c.id IN ({...ids})"
        )
        .scalar::<Value>()
        .await?;
        #[derive(serde::Deserialize)]
        struct Check {
            found: i64,
            problems: Vec<String>,
        }
        let check: Check = decode(rows)?;
        if check.found != count {
            return Ok(vec!["Ada konten yang tidak ditemukan atau dipilih dua kali.".into()]);
        }
        Ok(check.problems)
    }

    async fn available(&self, q: &str, product_id: Option<u64>) -> Result<Vec<ItemView>, AppError> {
        let (q, pattern) = (q.trim(), like(q));
        let rows = db::query!(
            "SELECT COALESCE(json_agg(t), '[]') FROM (
                SELECT c.id AS content_id, c.code, c.title,
                    CASE WHEN c.kind = 'subtest' THEN 'subtes' ELSE c.mode END AS category
                FROM contents c LEFT JOIN product_items i ON i.content_id = c.id
                WHERE c.status = 'ready' AND (i.product_id IS NULL OR i.product_id = {product_id}::bigint)
                    AND ({q}::text = '' OR c.title ILIKE {pattern} OR c.code ILIKE {pattern})
                ORDER BY c.id DESC LIMIT 30) t"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn offer(&self, id: u64) -> Result<Offer, AppError> {
        let row = db::query!(
            "SELECT json_build_object('product_id', p.id, 'name', p.name, 'kind', p.kind, 'price_idr', p.price_idr,
                'published', p.status = 'published',
                'content_ids', COALESCE((SELECT json_agg(i.content_id ORDER BY i.position)
                    FROM product_items i WHERE i.product_id = p.id), '[]'))
             FROM products p WHERE p.id = {id}"
        )
        .scalar::<Value>()
        .await?
        .ok_or(AppError::NotFound)?;
        decode(Some(row))
    }

    async fn storefront(&self, id: Option<u64>) -> Result<Vec<StoreProduct>, AppError> {
        let rows = db::query!(
            "SELECT COALESCE(json_agg(json_build_object('id', p.id, 'name', p.name, 'kind', p.kind, 'series', p.series,
                'price_idr', p.price_idr, 'summary', p.summary, 'description', p.description,
                'banner_path', p.banner_path,
                'updated_at', date_trunc('second', p.updated_at), 'items', (
                    SELECT COALESCE(json_agg(json_build_object('content_id', c.id, 'title', c.title,
                        'category', CASE WHEN c.kind = 'subtest' THEN 'subtes' ELSE c.mode END,
                        'subtests', v.subtests, 'question_count', v.question_count,
                        'duration_minutes', v.duration_minutes) ORDER BY i.position), '[]')
                    FROM product_items i JOIN contents c ON c.id = i.content_id
                    CROSS JOIN LATERAL (
                        SELECT json_agg(s.subtest_type ORDER BY s.position) AS subtests,
                            COALESCE(sum(s.question_target), 0) AS question_count,
                            COALESCE(sum(s.duration_minutes), 0) AS duration_minutes
                        FROM content_sections s WHERE s.version_id = c.current_version_id
                    ) v WHERE i.product_id = p.id)
             ) ORDER BY p.price_idr, p.id), '[]')
             FROM products p WHERE p.status = 'published' AND ({id}::bigint IS NULL OR p.id = {id})"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn options(&self) -> Result<Vec<SelectOption>, AppError> {
        let rows = db::query!(
            "SELECT COALESCE(json_agg(json_build_object('value', id::text, 'label', name) ORDER BY name), '[]')
             FROM products WHERE status <> 'draft'"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn favorites(&self, user_id: u64) -> Result<Vec<u64>, AppError> {
        let ids =
            db::query!("SELECT COALESCE(json_agg(product_id), '[]') FROM product_favorites WHERE user_id = {user_id}")
                .scalar::<Value>()
                .await?;
        decode(ids)
    }

    async fn toggle_favorite(&self, user_id: u64, product_id: u64) -> Result<bool, AppError> {
        let removed =
            db::query!("DELETE FROM product_favorites WHERE user_id = {user_id} AND product_id = {product_id}")
                .delete()
                .await?;
        if removed > 0 {
            return Ok(false);
        }
        let added = db::query!(
            "INSERT INTO product_favorites (user_id, product_id)
             SELECT {user_id}, id FROM products WHERE id = {product_id} AND status = 'published'
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
        if added.rows_affected() == 0 {
            return Err(AppError::NotFound);
        }
        Ok(true)
    }
}
