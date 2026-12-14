use touillebidouille::application::catalog::ListLaundries;
use touillebidouille::domain::catalog::{Laundry, LaundryId, RecipeId, RecipeSummary};

use super::fake_laundry_catalog::FakeLaundryCatalog;

fn recipe(id: i64, ingredients: u32, steps: u32) -> RecipeSummary {
    RecipeSummary {
        id: RecipeId(id),
        label: format!("recette {id}"),
        ingredient_count: ingredients,
        step_count: steps,
    }
}

fn laundry(id: i64, recipes: Vec<RecipeSummary>) -> Laundry {
    Laundry::restore(LaundryId(id), format!("lessive {id}"), None, recipes)
}

async fn list(laundries: Vec<Laundry>) -> Vec<Laundry> {
    ListLaundries::new(FakeLaundryCatalog::with(laundries))
        .execute()
        .await
        .expect("le double ne échoue pas")
}

// RM-02, RM-04 : lessives et recettes complètes rendues dans l'ordre du port.
#[tokio::test]
async fn should_return_laundries_with_their_recipes_when_every_recipe_is_complete() {
    let first = laundry(1, vec![recipe(10, 2, 3), recipe(11, 1, 1)]);
    let second = laundry(2, vec![recipe(20, 4, 2)]);

    let result = list(vec![first.clone(), second.clone()]).await;

    assert_eq!(result, vec![first, second]);
}

// RM-02 : sans recette complète, la lessive n'est pas visible.
#[tokio::test]
async fn should_hide_laundry_when_it_has_no_complete_recipe() {
    let visible = laundry(1, vec![recipe(10, 2, 3)]);
    let without_recipe = laundry(2, vec![]);
    let incomplete_only = laundry(3, vec![recipe(30, 0, 2)]);

    let result = list(vec![without_recipe, visible.clone(), incomplete_only]).await;

    assert_eq!(result, vec![visible]);
}

// RM-04 : une recette sans ingrédient n'est pas rendue.
#[tokio::test]
async fn should_hide_recipe_when_it_has_no_ingredient() {
    let complete = recipe(10, 2, 3);
    let no_ingredient = recipe(11, 0, 3);

    let result = list(vec![laundry(1, vec![no_ingredient, complete.clone()])]).await;

    assert_eq!(result, vec![laundry(1, vec![complete])]);
}

// RM-04 : une recette sans étape n'est pas rendue.
#[tokio::test]
async fn should_hide_recipe_when_it_has_no_step() {
    let complete = recipe(10, 2, 3);
    let no_step = recipe(11, 2, 0);

    let result = list(vec![laundry(1, vec![complete.clone(), no_step])]).await;

    assert_eq!(result, vec![laundry(1, vec![complete])]);
}
