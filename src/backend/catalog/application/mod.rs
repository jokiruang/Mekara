mod ports;
mod service;

pub use ports::{
    ItemView, Offer, ProductDetail, ProductFilter, ProductListItem, ProductRepository, SelectOption, StoreProduct,
};
pub use service::CatalogService;
