use crate::domain::catalog::{CatalogError, LaundryCatalog, Recipe, RecipeId};

pub struct GetRecipe<C: LaundryCatalog> {
    catalog: C,
}

impl<C: LaundryCatalog> GetRecipe<C> {
    pub fn new(catalog: C) -> Self {
        Self { catalog }
    }

    pub async fn execute(&self, id: RecipeId) -> Result<Recipe, CatalogError> {
        self.catalog
            .find_recipe(id)
            .await?
            .filter(Recipe::is_complete)
            .ok_or(CatalogError::RecipeNotFound)
    }
}
