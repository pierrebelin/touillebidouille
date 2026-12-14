use touillebidouille::domain::catalog::{CatalogError, Laundry, LaundryCatalog, Recipe, RecipeId};

pub struct FakeLaundryCatalog {
    laundries: Vec<Laundry>,
    recipes: Vec<Recipe>,
}

impl FakeLaundryCatalog {
    pub fn with(laundries: Vec<Laundry>) -> Self {
        Self { laundries, recipes: vec![] }
    }

    pub fn with_recipes(recipes: Vec<Recipe>) -> Self {
        Self { laundries: vec![], recipes }
    }
}

impl LaundryCatalog for FakeLaundryCatalog {
    async fn list_laundries(&self) -> Result<Vec<Laundry>, CatalogError> {
        Ok(self.laundries.clone())
    }

    async fn find_recipe(&self, id: RecipeId) -> Result<Option<Recipe>, CatalogError> {
        Ok(self.recipes.iter().find(|recipe| recipe.id == id).cloned())
    }
}
