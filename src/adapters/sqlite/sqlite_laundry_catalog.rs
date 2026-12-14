use std::collections::HashMap;

use sqlx::SqlitePool;

use crate::domain::catalog::{
    CatalogError, DosageUnit, Laundry, LaundryCatalog, LaundryId, Precaution, PrecautionId,
    Recipe, RecipeId, RecipeIngredient, RecipeSummary, RecipeYield, YieldUnit,
};

pub struct SqliteLaundryCatalog {
    pool: SqlitePool,
}

impl SqliteLaundryCatalog {
    pub fn new(pool: SqlitePool) -> SqliteLaundryCatalog {
        SqliteLaundryCatalog { pool }
    }
}

fn storage(error: sqlx::Error) -> CatalogError {
    CatalogError::Storage(error.to_string())
}

impl LaundryCatalog for SqliteLaundryCatalog {
    async fn list_laundries(&self) -> Result<Vec<Laundry>, CatalogError> {
        let laundries: Vec<(i64, String, Option<String>)> =
            sqlx::query_as("SELECT id, name, description FROM laundries ORDER BY id")
                .fetch_all(&self.pool)
                .await
                .map_err(storage)?;
        let recipes: Vec<(i64, i64, String, i64, i64)> = sqlx::query_as(
            "SELECT r.laundry_id, r.id, r.label, \
             (SELECT COUNT(*) FROM recipe_ingredients ri WHERE ri.recipe_id = r.id), \
             (SELECT COUNT(*) FROM recipe_steps rs WHERE rs.recipe_id = r.id) \
             FROM recipes r ORDER BY r.id",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(storage)?;

        let mut by_laundry: HashMap<i64, Vec<RecipeSummary>> = HashMap::new();
        for (laundry_id, id, label, ingredients, steps) in recipes {
            by_laundry.entry(laundry_id).or_default().push(RecipeSummary {
                id: RecipeId(id),
                label,
                ingredient_count: ingredients as u32,
                step_count: steps as u32,
            });
        }

        Ok(laundries
            .into_iter()
            .map(|(id, name, description)| {
                let recipes = by_laundry.remove(&id).unwrap_or_default();
                Laundry::restore(LaundryId(id), name, description, recipes)
            })
            .collect())
    }

    async fn find_recipe(&self, id: RecipeId) -> Result<Option<Recipe>, CatalogError> {
        let header: Option<(i64, i64, String, String, f64, String)> = sqlx::query_as(
            "SELECT r.laundry_id, l.id, l.name, r.label, r.yield_quantity, r.yield_unit \
             FROM recipes r JOIN laundries l ON l.id = r.laundry_id WHERE r.id = ?",
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(storage)?;
        let Some((laundry_id, _, laundry_name, label, yield_quantity, yield_unit)) = header else {
            return Ok(None);
        };

        let rows: Vec<(i64, String, f64, String, Option<i64>, Option<String>)> = sqlx::query_as(
            "SELECT i.id, i.name, ri.quantity, ri.unit, p.id, p.text \
             FROM recipe_ingredients ri \
             JOIN ingredients i ON i.id = ri.ingredient_id \
             LEFT JOIN ingredient_precautions ip ON ip.ingredient_id = i.id \
             LEFT JOIN precautions p ON p.id = ip.precaution_id \
             WHERE ri.recipe_id = ? \
             ORDER BY ri.rowid, p.id",
        )
        .bind(id.0)
        .fetch_all(&self.pool)
        .await
        .map_err(storage)?;
        let mut ingredients: Vec<RecipeIngredient> = Vec::new();
        for (ingredient_id, name, quantity, unit, precaution_id, precaution_text) in rows {
            if ingredients.last().map(|i| i.ingredient_id) != Some(ingredient_id) {
                ingredients.push(RecipeIngredient {
                    ingredient_id,
                    name,
                    quantity,
                    unit: dosage_unit(&unit)?,
                    precautions: Vec::new(),
                });
            }
            if let (Some(precaution_id), Some(text), Some(current)) =
                (precaution_id, precaution_text, ingredients.last_mut())
            {
                current.precautions.push(Precaution { id: PrecautionId(precaution_id), text });
            }
        }

        let steps: Vec<String> = sqlx::query_scalar(
            "SELECT text FROM recipe_steps WHERE recipe_id = ? ORDER BY position",
        )
        .bind(id.0)
        .fetch_all(&self.pool)
        .await
        .map_err(storage)?;

        let recipe_yield = RecipeYield {
            quantity: yield_quantity,
            unit: match yield_unit.as_str() {
                "litre" => YieldUnit::Litre,
                "wash" => YieldUnit::Wash,
                other => return Err(CatalogError::Storage(format!("unknown yield unit {other}"))),
            },
        };
        Ok(Some(Recipe::restore(
            id,
            LaundryId(laundry_id),
            laundry_name,
            label,
            recipe_yield,
            ingredients,
            steps,
        )))
    }
}

fn dosage_unit(code: &str) -> Result<DosageUnit, CatalogError> {
    match code {
        "g" => Ok(DosageUnit::Gram),
        "kg" => Ok(DosageUnit::Kilogram),
        "ml" => Ok(DosageUnit::Millilitre),
        "l" => Ok(DosageUnit::Litre),
        "cuillere_a_soupe" => Ok(DosageUnit::Tablespoon),
        "cuillere_a_cafe" => Ok(DosageUnit::Teaspoon),
        other => Err(CatalogError::Storage(format!("unknown dosage unit {other}"))),
    }
}
