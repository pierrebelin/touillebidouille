mod laundries;
mod recipes;

use std::future::Future;
use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;

use crate::application::catalog::{GetRecipe, ListLaundries};
use crate::domain::catalog::{CatalogError, Laundry, LaundryCatalog, Recipe, RecipeId};

pub fn router<C: LaundryCatalog + Send + Sync + 'static>(catalog: C) -> Router {
    let catalog = Shared(Arc::new(catalog));
    let laundries = Router::new()
        .route("/laundries", get(laundries::list::<Shared<C>>))
        .with_state(Arc::new(ListLaundries::new(catalog.clone())));
    let recipes = Router::new()
        .route("/recipes/{id}", get(recipes::get::<Shared<C>>))
        .with_state(Arc::new(GetRecipe::new(catalog)));
    laundries.merge(recipes)
}

/// Catalogue partagé entre les cas d'usage du routeur.
struct Shared<C>(Arc<C>);

impl<C> Clone for Shared<C> {
    fn clone(&self) -> Self {
        Shared(self.0.clone())
    }
}

impl<C: LaundryCatalog + Send + Sync> LaundryCatalog for Shared<C> {
    fn list_laundries(&self) -> impl Future<Output = Result<Vec<Laundry>, CatalogError>> + Send {
        self.0.list_laundries()
    }

    fn find_recipe(
        &self,
        id: RecipeId,
    ) -> impl Future<Output = Result<Option<Recipe>, CatalogError>> + Send {
        self.0.find_recipe(id)
    }
}

impl IntoResponse for CatalogError {
    fn into_response(self) -> Response {
        match self {
            CatalogError::Storage(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
            CatalogError::RecipeNotFound => StatusCode::NOT_FOUND.into_response(),
        }
    }
}
