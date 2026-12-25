mod storefront;

pub use storefront::favorites as favorite_products;

use laravel::auth::Auth;
use laravel::head::Head;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::backend::accounts::http::Operator;
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::catalog::application::{CatalogService, ItemView, ProductDetail, ProductFilter, ProductRepository};
use crate::backend::catalog::domain::{Product, ProductKind, ProductStatus};
use crate::backend::catalog::infrastructure::PgProductRepository;
use crate::backend::content::application::MediaLibrary;
use crate::backend::content::infrastructure::{MediaStore, signed_url};
use crate::shared::AppError;
use crate::shared::http::{ApiResult, body, or_abort};

/// Bisa dibuka tanpa login.
pub fn public_routes(route: &mut Router) {
    route.get("/", storefront::landing);
    route.get("/catalog", storefront::index).with_head(
        Head::new()
            .title("Katalog Paket Belajar")
            .description("Pilih paket tryout, latihan, dan simulasi UTBK-SNBT yang cocok dengan ritme belajarmu. Sekali bayar, lengkap dengan pembahasan."),
    );
    route.get("/catalog/{id}", storefront::show);
}

pub fn student_routes(route: &mut Router) {
    route.post("/api/products/{id}/favorite", storefront::toggle_favorite);
}

/// Dipasang di dalam grup `/admin/superadmin`.
pub fn routes(route: &mut Router) {
    route
        .get("/products", index)
        .with_head(Head::new().title("Product List"));
    route
        .get("/products/create", create)
        .with_head(Head::new().title("Tambah Produk"));
    route
        .get("/products/{id}/edit", edit)
        .with_head(Head::new().title("Edit Produk"));
    route.get("/api/products/available-contents", available);
    route.post("/api/products", store);
    route.post("/api/products/{id}", update);
    route.post("/api/products/{id}/publish", publish);
    route.post("/api/products/{id}/unpublish", unpublish);
    route.post("/api/products/{id}/archive", archive);
    route.post("/api/products/{id}/unarchive", unarchive);
    route.post("/api/products/{id}/duplicate", duplicate);
}

#[laravel::query]
pub struct ProductQuery {
    #[default]
    q: String,
    #[default]
    kind: String,
    #[default]
    series: String,
    #[default]
    status: String,
    #[default = 1]
    page: u32,
}

#[laravel::query]
pub struct AvailableQuery {
    #[default]
    q: String,
    product_id: Option<u64>,
}

#[derive(Deserialize)]
struct ProductInput {
    name: String,
    kind: String,
    series: String,
    price_idr: i64,
    summary: String,
    description: String,
    banner_path: Option<String>,
    content_ids: Vec<u64>,
}

impl ProductInput {
    async fn into_product(self, id: Option<u64>) -> Result<Product, AppError> {
        if let Some(path) = &self.banner_path
            && !MediaStore.exists(path).await?
        {
            return Err(AppError::invalid("Banner tidak dikenal. Unggah ulang gambarnya."));
        }
        Ok(Product {
            id,
            name: self.name,
            kind: ProductKind::parse(&self.kind).ok_or_else(|| AppError::invalid("Jenis produk tidak dikenal."))?,
            series: self.series,
            price_idr: self.price_idr,
            summary: self.summary,
            description: self.description,
            banner_path: self.banner_path,
            status: ProductStatus::Draft,
            content_ids: self.content_ids,
        })
    }
}

fn service() -> CatalogService<'static, PgProductRepository> {
    CatalogService::new(&PgProductRepository)
}

async fn index(Query(query): Query<ProductQuery>) -> laravel::Result<Page> {
    let filters = json!({ "q": query.q, "kind": query.kind, "series": query.series, "status": query.status });
    let filter = ProductFilter {
        q: query.q,
        kind: query.kind,
        series: query.series,
        status: query.status,
        page: query.page,
    };
    let products = or_abort(PgProductRepository.list(&filter).await)?;
    Ok(inertia::render("Admin/Products/Index", props! { products, filters }))
}

async fn create() -> Page {
    inertia::render("Admin/Products/Form", props! { product => None::<ProductDetail> })
}

async fn edit(Params(id): Params<u64>) -> laravel::Result<Page> {
    let product = or_abort(PgProductRepository.detail(id).await)?;
    let banner_url = signed_url(product.banner_path.as_deref(), 60).await;
    let mut product = serde_json::to_value(product)?;
    product["banner_url"] = json!(banner_url);
    Ok(inertia::render("Admin/Products/Form", props! { product }))
}

async fn available(Query(query): Query<AvailableQuery>) -> laravel::Result<Json<Vec<ItemView>>> {
    Ok(Json(or_abort(
        PgProductRepository.available(&query.q, query.product_id).await,
    )?))
}

async fn store(auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let input: ProductInput = body(&request)?;
    let entry = operator
        .entry("product.create")
        .on("product", "")
        .with("nama", &input.name);
    operator
        .run(entry, async {
            let product = input.into_product(None).await?;
            Ok(ApiResult::ok(service().save(product, operator.actor.id).await?))
        })
        .await
}

async fn update(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let input: ProductInput = body(&request)?;
    let entry = operator
        .entry("product.update")
        .on("product", id)
        .with("harga", input.price_idr)
        .with("isi", format!("{:?}", input.content_ids));
    operator
        .run(entry, async {
            let product = input.into_product(Some(id)).await?;
            Ok(ApiResult::ok(service().save(product, operator.actor.id).await?))
        })
        .await
}

async fn publish(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    operator
        .run(operator.entry("product.publish").on("product", id), async {
            service().publish(id).await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

async fn unpublish(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    operator
        .run(operator.entry("product.unpublish").on("product", id), async {
            service().unpublish(id).await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

async fn archive(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    operator
        .run(operator.entry("product.archive").on("product", id), async {
            service().archive(id).await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

async fn unarchive(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    operator
        .run(operator.entry("product.unarchive").on("product", id), async {
            service().unarchive(id).await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

async fn duplicate(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let entry = operator.entry("product.duplicate").on("product", "").with("asal", id);
    operator
        .run(entry, async {
            Ok(ApiResult::ok(service().duplicate(id, operator.actor.id).await?))
        })
        .await
}
