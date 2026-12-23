mod app;
pub mod backend;
pub mod config;
mod inertia;
mod routes;
mod schedule;
pub mod shared;
pub mod testing;

pub use app::{configure, create};
