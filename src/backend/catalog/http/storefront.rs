use laravel::auth::{Auth, Authenticated};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::backend::access::application::AccessRepository;
use crate::backend::access::infrastructure::PgAccessRepository;
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::catalog::application::{ProductRepository, StoreProduct};
use crate::backend::catalog::infrastructure::PgProductRepository;
use crate::backend::content::infrastructure::signed_url;
use crate::shared::http::{ApiResult, or_abort, respond};

async fn present(product: StoreProduct, owned: &[u64], favorites: &[u64]) -> Value {
    let banner_url = signed_url(product.banner_path.as_deref(), 240).await;
    let is_owned = product.items.iter().any(|item| owned.contains(&item.content_id));
    json!({
        "id": product.id, "name": product.name, "kind": product.kind, "series": product.series,
        "price_idr": product.price_idr, "summary": product.summary, "description": product.description,
        "banner_url": banner_url, "items": product.items, "owned": is_owned,
        "favorite": favorites.contains(&product.id),
    })
}

async fn products(auth: &Auth<User>, id: Option<u64>) -> laravel::Result<Vec<Value>> {
    let (owned, favorites) = match auth.user().await? {
        Some(user) => (
            or_abort(PgAccessRepository.owned(user.id).await)?,
            or_abort(PgProductRepository.favorites(user.id).await)?,
        ),
        None => (vec![], vec![]),
    };
    let mut products = Vec::new();
    for product in or_abort(PgProductRepository.storefront(id).await)? {
        products.push(present(product, &owned, &favorites).await);
    }
    Ok(products)
}

pub async fn favorites(auth: &Auth<User>) -> laravel::Result<Vec<Value>> {
    let mut products = products(auth, None).await?;
    products.retain(|product| product["favorite"] == true);
    Ok(products)
}

pub async fn toggle_favorite(
    Params(id): Params<u64>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<ApiResult>> {
    respond(
        PgProductRepository
            .toggle_favorite(user.id, id)
            .await
            .map(|_| ApiResult::ok(id)),
    )
}

pub async fn landing(auth: Auth<User>) -> laravel::Result<Page> {
    let products = products(&auth, None).await?;
    Ok(inertia::render("Landing/Index", props! { products }))
}

pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let products = products(&auth, None).await?;
    Ok(inertia::render("Catalog/Index", props! { products }))
}

pub async fn show(Params(id): Params<u64>, auth: Auth<User>) -> laravel::Result<Page> {
    let product = products(&auth, Some(id)).await?.pop().or_abort(404)?;
    Ok(inertia::render("Catalog/Show", props! { product }))
}
