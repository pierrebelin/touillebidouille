#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaundryId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecipeId(pub i64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeSummary {
    pub id: RecipeId,
    pub label: String,
    pub ingredient_count: u32,
    pub step_count: u32,
}

impl RecipeSummary {
    pub fn is_complete(&self) -> bool {
        self.ingredient_count > 0 && self.step_count > 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Laundry {
    pub id: LaundryId,
    pub name: String,
    pub description: Option<String>,
    pub recipes: Vec<RecipeSummary>,
}

impl Laundry {
    pub fn restore(
        id: LaundryId,
        name: String,
        description: Option<String>,
        recipes: Vec<RecipeSummary>,
    ) -> Laundry {
        Laundry { id, name, description, recipes }
    }

    pub fn visible(mut self) -> Option<Laundry> {
        self.recipes.retain(RecipeSummary::is_complete);
        if self.recipes.is_empty() { None } else { Some(self) }
    }
}
