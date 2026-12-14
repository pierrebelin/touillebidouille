mod catalog;
mod recipe;

use std::future::Future;
use std::sync::Arc;

use axum::Router;
use axum::routing::get;
use leptos::config::LeptosOptions;

use crate::application::catalog::{GetRecipe, ListLaundries};
use crate::domain::catalog::{CatalogError, Laundry, LaundryCatalog, Recipe, RecipeId};

use catalog::{CatalogState, stylesheet, stylesheet_path};
use recipe::RecipeState;

/// Pages HTML du catalogue, rendues côté serveur.
pub fn app<C: LaundryCatalog + Send + Sync + 'static>(catalog: C, options: LeptosOptions) -> Router {
    let stylesheet_path = stylesheet_path(&options);
    let catalog = Shared(Arc::new(catalog));
    let laundries = Router::new()
        .route("/", get(catalog::page::<Shared<C>>))
        .with_state(Arc::new(CatalogState {
            use_case: ListLaundries::new(catalog.clone()),
            stylesheet: stylesheet_path.clone(),
        }));
    let recipes = Router::new()
        .route("/recettes/{id}", get(recipe::page::<Shared<C>>))
        .with_state(Arc::new(RecipeState {
            use_case: GetRecipe::new(catalog),
            stylesheet: stylesheet_path.clone(),
        }));
    laundries.merge(recipes).route(&stylesheet_path, get(stylesheet))
}

/// Catalogue partagé entre les cas d'usage des pages.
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
