use touillebidouille::application::catalog::GetRecipe;
use touillebidouille::domain::catalog::{
    CatalogError, DosageUnit, LaundryId, Precaution, PrecautionId, Recipe, RecipeId,
    RecipeIngredient, RecipeYield, YieldUnit,
};

use super::fake_laundry_catalog::FakeLaundryCatalog;

const RECIPE_ID: RecipeId = RecipeId(1);

fn precaution(id: i64, text: &str) -> Precaution {
    Precaution { id: PrecautionId(id), text: text.to_string() }
}

fn ingredient(id: i64, name: &str, precautions: Vec<Precaution>) -> RecipeIngredient {
    RecipeIngredient {
        ingredient_id: id,
        name: name.to_string(),
        quantity: 2.0,
        unit: DosageUnit::Tablespoon,
        precautions,
    }
}

fn recipe(ingredients: Vec<RecipeIngredient>, steps: Vec<&str>) -> Recipe {
    Recipe {
        id: RECIPE_ID,
        laundry_id: LaundryId(1),
        laundry_name: "lessive maison".to_string(),
        label: "recette 1".to_string(),
        recipe_yield: RecipeYield { quantity: 1.0, unit: YieldUnit::Litre },
        ingredients,
        steps: steps.into_iter().map(String::from).collect(),
    }
}

async fn get(recipes: Vec<Recipe>) -> Result<Recipe, CatalogError> {
    GetRecipe::new(FakeLaundryCatalog::with_recipes(recipes)).execute(RECIPE_ID).await
}

// RM-04, RM-12 : recette complète rendue telle que lue, étapes dans l'ordre du port.
#[tokio::test]
async fn should_return_recipe_with_ingredients_and_steps_when_recipe_is_complete() {
    let complete = recipe(
        vec![ingredient(1, "cristaux de soude", vec![]), ingredient(2, "savon", vec![])],
        vec!["Mélanger", "Laisser reposer"],
    );

    let result = get(vec![complete.clone()]).await;

    assert_eq!(result, Ok(complete));
}

// RM-09 : une précaution partagée par plusieurs ingrédients n'est rendue qu'une fois.
#[tokio::test]
async fn should_list_each_precaution_once_when_ingredients_share_it() {
    let gloves = precaution(1, "Porter des gants");
    let eyes = precaution(2, "Éviter le contact avec les yeux");
    let dust = precaution(3, "Ne pas inhaler la poudre");
    let complete = recipe(
        vec![
            ingredient(1, "cristaux de soude", vec![gloves.clone(), eyes.clone()]),
            ingredient(2, "percarbonate", vec![gloves.clone(), dust.clone()]),
        ],
        vec!["Mélanger"],
    );

    let result = get(vec![complete]).await.expect("recette complète").precautions();

    assert_eq!(result, vec![gloves, eyes, dust]);
}

// RM-09 : deux identifiants de même texte restent deux précautions.
#[tokio::test]
async fn should_keep_both_precautions_when_same_text_has_different_ids() {
    let first = precaution(4, "Porter des gants");
    let second = precaution(5, "Porter des gants");
    let complete = recipe(
        vec![
            ingredient(1, "cristaux de soude", vec![first.clone()]),
            ingredient(2, "percarbonate", vec![second.clone()]),
        ],
        vec!["Mélanger"],
    );

    let result = get(vec![complete]).await.expect("recette complète").precautions();

    assert_eq!(result, vec![first, second]);
}

// RM-04 : recette absente du port → introuvable.
#[tokio::test]
async fn should_refuse_with_recipe_not_found_when_recipe_does_not_exist() {
    let result = get(vec![]).await;

    assert_eq!(result, Err(CatalogError::RecipeNotFound));
}

// RM-04 : recette sans ingrédient → introuvable.
#[tokio::test]
async fn should_refuse_with_recipe_not_found_when_recipe_has_no_ingredient() {
    let result = get(vec![recipe(vec![], vec!["Mélanger"])]).await;

    assert_eq!(result, Err(CatalogError::RecipeNotFound));
}

// RM-04 : recette sans étape → introuvable.
#[tokio::test]
async fn should_refuse_with_recipe_not_found_when_recipe_has_no_step() {
    let result = get(vec![recipe(vec![ingredient(1, "savon", vec![])], vec![])]).await;

    assert_eq!(result, Err(CatalogError::RecipeNotFound));
}
