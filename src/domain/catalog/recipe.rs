use super::{LaundryId, RecipeId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrecautionId(pub i64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Precaution {
    pub id: PrecautionId,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum YieldUnit {
    Litre,
    Wash,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RecipeYield {
    pub quantity: f64,
    pub unit: YieldUnit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DosageUnit {
    Gram,
    Kilogram,
    Millilitre,
    Litre,
    Tablespoon,
    Teaspoon,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecipeIngredient {
    pub ingredient_id: i64,
    pub name: String,
    pub quantity: f64,
    pub unit: DosageUnit,
    pub precautions: Vec<Precaution>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Recipe {
    pub id: RecipeId,
    pub laundry_id: LaundryId,
    pub laundry_name: String,
    pub label: String,
    pub recipe_yield: RecipeYield,
    pub ingredients: Vec<RecipeIngredient>,
    pub steps: Vec<String>,
}

impl Recipe {
    pub fn restore(
        id: RecipeId,
        laundry_id: LaundryId,
        laundry_name: String,
        label: String,
        recipe_yield: RecipeYield,
        ingredients: Vec<RecipeIngredient>,
        steps: Vec<String>,
    ) -> Recipe {
        Recipe { id, laundry_id, laundry_name, label, recipe_yield, ingredients, steps }
    }

    pub fn is_complete(&self) -> bool {
        !self.ingredients.is_empty() && !self.steps.is_empty()
    }

    pub fn precautions(&self) -> Vec<Precaution> {
        let mut seen = Vec::new();
        let mut precautions: Vec<Precaution> = Vec::new();
        for precaution in self.ingredients.iter().flat_map(|i| &i.precautions) {
            if !seen.contains(&precaution.id) {
                seen.push(precaution.id);
                precautions.push(precaution.clone());
            }
        }
        precautions
    }
}
