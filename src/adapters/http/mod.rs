mod laundries;

use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;

use crate::application::catalog::ListLaundries;
use crate::domain::catalog::{CatalogError, LaundryCatalog};

pub fn router<C: LaundryCatalog + Send + Sync + 'static>(catalog: C) -> Router {
    Router::new()
        .route("/laundries", get(laundries::list::<C>))
        .with_state(Arc::new(ListLaundries::new(catalog)))
}

impl IntoResponse for CatalogError {
    fn into_response(self) -> Response {
        match self {
            CatalogError::Storage(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }
}
