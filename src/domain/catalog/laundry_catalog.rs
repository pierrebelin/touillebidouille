use std::future::Future;

use super::Laundry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogError {
    Storage(String),
}

pub trait LaundryCatalog {
    fn list_laundries(&self) -> impl Future<Output = Result<Vec<Laundry>, CatalogError>> + Send;
}
