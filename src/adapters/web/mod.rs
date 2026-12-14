mod catalog;

use std::sync::Arc;

use axum::Router;
use axum::routing::get;
use leptos::config::LeptosOptions;

use crate::application::catalog::ListLaundries;
use crate::domain::catalog::LaundryCatalog;

use catalog::{CatalogState, stylesheet, stylesheet_path};

/// Pages HTML du catalogue, rendues côté serveur.
pub fn app<C: LaundryCatalog + Send + Sync + 'static>(catalog: C, options: LeptosOptions) -> Router {
    let stylesheet_path = stylesheet_path(&options);
    let state = Arc::new(CatalogState {
        use_case: ListLaundries::new(catalog),
        stylesheet: stylesheet_path.clone(),
    });
    Router::new()
        .route("/", get(catalog::page::<C>))
        .with_state(state)
        .route(&stylesheet_path, get(stylesheet))
}
