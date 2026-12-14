use std::collections::HashMap;

use sqlx::SqlitePool;

use crate::domain::catalog::{
    CatalogError, Laundry, LaundryCatalog, LaundryId, RecipeId, RecipeSummary,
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
}
