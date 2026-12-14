use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use serde::Serialize;
use serde_json::Value;

use crate::application::catalog::GetRecipe;
use crate::domain::catalog::{
    CatalogError, DosageUnit, LaundryCatalog, Precaution, Recipe, RecipeId, YieldUnit,
};

#[derive(Serialize)]
pub struct RecipeBody {
    id: i64,
    laundry: LaundryRef,
    label: String,
    #[serde(rename = "yield")]
    recipe_yield: YieldBody,
    ingredients: Vec<IngredientBody>,
    steps: Vec<String>,
    precautions: Vec<PrecautionBody>,
}

#[derive(Serialize)]
struct LaundryRef {
    id: i64,
    name: String,
}

#[derive(Serialize)]
struct YieldBody {
    quantity: Value,
    unit: &'static str,
}

#[derive(Serialize)]
struct IngredientBody {
    id: i64,
    name: String,
    quantity: f64,
    unit: &'static str,
}

#[derive(Serialize)]
struct PrecautionBody {
    id: i64,
    text: String,
}

impl From<Precaution> for PrecautionBody {
    fn from(precaution: Precaution) -> Self {
        Self { id: precaution.id.0, text: precaution.text }
    }
}

fn dosage_code(unit: DosageUnit) -> &'static str {
    match unit {
        DosageUnit::Gram => "g",
        DosageUnit::Kilogram => "kg",
        DosageUnit::Millilitre => "ml",
        DosageUnit::Litre => "l",
        DosageUnit::Tablespoon => "tbsp",
        DosageUnit::Teaspoon => "tsp",
    }
}

impl From<Recipe> for RecipeBody {
    fn from(recipe: Recipe) -> Self {
        let precautions = recipe.precautions().into_iter().map(PrecautionBody::from).collect();
        let quantity = match recipe.recipe_yield.unit {
            YieldUnit::Wash => Value::from(recipe.recipe_yield.quantity as i64),
            YieldUnit::Litre => Value::from(recipe.recipe_yield.quantity),
        };
        let unit = match recipe.recipe_yield.unit {
            YieldUnit::Wash => "wash",
            YieldUnit::Litre => "litre",
        };
        Self {
            id: recipe.id.0,
            laundry: LaundryRef { id: recipe.laundry_id.0, name: recipe.laundry_name },
            label: recipe.label,
            recipe_yield: YieldBody { quantity, unit },
            ingredients: recipe
                .ingredients
                .into_iter()
                .map(|i| IngredientBody {
                    id: i.ingredient_id,
                    name: i.name,
                    quantity: i.quantity,
                    unit: dosage_code(i.unit),
                })
                .collect(),
            steps: recipe.steps,
            precautions,
        }
    }
}

pub async fn get<C: LaundryCatalog + Send + Sync + 'static>(
    State(use_case): State<Arc<GetRecipe<C>>>,
    Path(id): Path<String>,
) -> Result<Json<RecipeBody>, CatalogError> {
    let id: i64 = id.parse().map_err(|_| CatalogError::RecipeNotFound)?;
    let recipe = use_case.execute(RecipeId(id)).await?;
    Ok(Json(RecipeBody::from(recipe)))
}
