use std::future::Future;

use super::error::ContentAppError;
use crate::modules::content::domain::{Content, ContentKind, ContentStatus};

#[derive(Debug, Clone, PartialEq)]
pub struct ContentSummary {
    pub id: u64,
    pub title: String,
    pub kind: ContentKind,
    pub status: ContentStatus,
}

pub trait ContentRepository {
    fn insert(&self, content: &Content, created_by: u64) -> impl Future<Output = Result<u64, ContentAppError>> + Send;
    fn find(&self, id: u64) -> impl Future<Output = Result<Option<Content>, ContentAppError>> + Send;
    fn update(&self, content: &Content) -> impl Future<Output = Result<(), ContentAppError>> + Send;
    fn list(&self) -> impl Future<Output = Result<Vec<ContentSummary>, ContentAppError>> + Send;
}
