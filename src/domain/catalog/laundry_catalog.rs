use std::future::Future;

use super::{Laundry, Recipe, RecipeId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogError {
    Storage(String),
    RecipeNotFound,
}

pub trait LaundryCatalog {
    fn list_laundries(&self) -> impl Future<Output = Result<Vec<Laundry>, CatalogError>> + Send;

    fn find_recipe(
        &self,
        id: RecipeId,
    ) -> impl Future<Output = Result<Option<Recipe>, CatalogError>> + Send;
}
