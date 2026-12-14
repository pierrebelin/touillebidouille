use super::*;
use touillebidouille::adapters::sqlite::SqliteLaundryCatalog;
use touillebidouille::domain::catalog::{
    DosageUnit, LaundryCatalog, PrecautionId, RecipeId, YieldUnit,
};

async fn insert_precaution(pool: &SqlitePool, text: &str) -> i64 {
    sqlx::query("INSERT INTO precautions (text) VALUES (?) RETURNING id")
        .bind(text)
        .fetch_one(pool)
        .await
        .map(|row| sqlx::Row::get::<i64, _>(&row, 0))
        .expect("precaution inserted")
}

async fn link_precaution(pool: &SqlitePool, ingredient_id: i64, precaution_id: i64) {
    sqlx::query("INSERT INTO ingredient_precautions (ingredient_id, precaution_id) VALUES (?, ?)")
        .bind(ingredient_id)
        .bind(precaution_id)
        .execute(pool)
        .await
        .expect("precaution linked");
}

/// [RM catalog/RM-09]
#[tokio::test]
async fn should_find_recipe_with_ingredients_precautions_and_steps_when_recipe_exists() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive maison", None).await.unwrap();
    let recipe = insert_recipe(&pool, laundry, "Classique", 10.0, "wash").await.unwrap();
    let soda = insert_ingredient(&pool, "Soude").await;
    let gloves = insert_precaution(&pool, "Porter des gants").await;
    let eyes = insert_precaution(&pool, "Éviter les yeux").await;
    link_precaution(&pool, soda, eyes).await;
    link_precaution(&pool, soda, gloves).await;
    insert_recipe_ingredient(&pool, recipe, soda, 2.0, "cuillere_a_soupe").await.unwrap();
    insert_step(&pool, recipe, 1, "Mélanger").await.unwrap();
    let catalog = SqliteLaundryCatalog::new(pool);

    let found = catalog.find_recipe(RecipeId(recipe)).await.unwrap().expect("recipe found");

    assert_eq!(found.id, RecipeId(recipe));
    assert_eq!(found.laundry_name, "Lessive maison");
    assert_eq!(found.label, "Classique");
    assert_eq!(found.recipe_yield.unit, YieldUnit::Wash);
    assert_eq!(found.recipe_yield.quantity, 10.0);
    assert_eq!(found.steps, vec!["Mélanger".to_string()]);
    assert_eq!(found.ingredients.len(), 1);
    let ingredient = &found.ingredients[0];
    assert_eq!(ingredient.ingredient_id, soda);
    assert_eq!(ingredient.unit, DosageUnit::Tablespoon);
    let ids: Vec<PrecautionId> = ingredient.precautions.iter().map(|p| p.id).collect();
    assert_eq!(ids, vec![PrecautionId(gloves), PrecautionId(eyes)]);
    assert_eq!(ingredient.precautions[0].text, "Porter des gants");
}

/// [RM catalog/RM-12]
#[tokio::test]
async fn should_return_steps_in_position_order_when_inserted_out_of_order() {
    let pool = migrated_pool().await;
    let (_, recipe) = laundry_with_recipe(&pool).await;
    insert_step(&pool, recipe, 3, "Verser").await.unwrap();
    insert_step(&pool, recipe, 1, "Mélanger").await.unwrap();
    insert_step(&pool, recipe, 2, "Chauffer").await.unwrap();
    let catalog = SqliteLaundryCatalog::new(pool);

    let found = catalog.find_recipe(RecipeId(recipe)).await.unwrap().unwrap();

    assert_eq!(found.steps, vec!["Mélanger", "Chauffer", "Verser"]);
}

/// [RM catalog/RM-09]
#[tokio::test]
async fn should_return_ingredients_in_insertion_order_when_recipe_has_several() {
    let pool = migrated_pool().await;
    let (_, recipe) = laundry_with_recipe(&pool).await;
    let first = insert_ingredient(&pool, "Premier").await;
    let second = insert_ingredient(&pool, "Deuxième").await;
    let third = insert_ingredient(&pool, "Troisième").await;
    insert_recipe_ingredient(&pool, recipe, second, 1.0, "g").await.unwrap();
    insert_recipe_ingredient(&pool, recipe, third, 1.0, "kg").await.unwrap();
    insert_recipe_ingredient(&pool, recipe, first, 1.0, "ml").await.unwrap();
    let catalog = SqliteLaundryCatalog::new(pool);

    let found = catalog.find_recipe(RecipeId(recipe)).await.unwrap().unwrap();

    let ids: Vec<i64> = found.ingredients.iter().map(|i| i.ingredient_id).collect();
    assert_eq!(ids, vec![second, third, first]);
}

/// [RM catalog/RM-04]
#[tokio::test]
async fn should_return_none_when_recipe_does_not_exist() {
    let pool = migrated_pool().await;
    let catalog = SqliteLaundryCatalog::new(pool);

    let found = catalog.find_recipe(RecipeId(999)).await.unwrap();

    assert!(found.is_none());
}
