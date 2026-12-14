use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::Serialize;

use crate::application::catalog::ListLaundries;
use crate::domain::catalog::{CatalogError, Laundry, LaundryCatalog, RecipeSummary};

#[derive(Serialize)]
pub struct LaundryBody {
    id: i64,
    name: String,
    description: Option<String>,
    recipes: Vec<RecipeBody>,
}

#[derive(Serialize)]
pub struct RecipeBody {
    id: i64,
    label: String,
}

impl From<RecipeSummary> for RecipeBody {
    fn from(recipe: RecipeSummary) -> Self {
        Self { id: recipe.id.0, label: recipe.label }
    }
}

impl From<Laundry> for LaundryBody {
    fn from(laundry: Laundry) -> Self {
        Self {
            id: laundry.id.0,
            name: laundry.name,
            description: laundry.description,
            recipes: laundry.recipes.into_iter().map(RecipeBody::from).collect(),
        }
    }
}

pub async fn list<C: LaundryCatalog + Send + Sync + 'static>(
    State(use_case): State<Arc<ListLaundries<C>>>,
) -> Result<Json<Vec<LaundryBody>>, CatalogError> {
    let laundries = use_case.execute().await?;
    Ok(Json(laundries.into_iter().map(LaundryBody::from).collect()))
}
