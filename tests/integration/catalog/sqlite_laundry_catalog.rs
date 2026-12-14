use super::*;
use touillebidouille::adapters::sqlite::SqliteLaundryCatalog;
use touillebidouille::domain::catalog::LaundryCatalog;

#[tokio::test]
async fn should_list_laundries_in_creation_order_when_several_are_published() {
    let pool = migrated_pool().await;
    insert_laundry(&pool, "B", None).await.unwrap();
    insert_laundry(&pool, "A", Some("Douce")).await.unwrap();
    let catalog = SqliteLaundryCatalog::new(pool);

    let laundries = catalog.list_laundries().await.unwrap();

    let names: Vec<&str> = laundries.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, vec!["B", "A"]);
    assert_eq!(laundries[1].description.as_deref(), Some("Douce"));
}

#[tokio::test]
async fn should_list_recipes_in_creation_order_with_ingredient_and_step_counts_when_laundry_has_several()
 {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive", None).await.unwrap();
    let full = insert_recipe(&pool, laundry, "Complète", 2.0, "litre")
        .await
        .unwrap();
    let bare = insert_recipe(&pool, laundry, "Sans étape", 1.0, "litre")
        .await
        .unwrap();
    let soda = insert_ingredient(&pool, "Ingrédient test 1").await;
    let soap = insert_ingredient(&pool, "Ingrédient test 2").await;
    insert_recipe_ingredient(&pool, full, soda, 10.0, "g").await.unwrap();
    insert_recipe_ingredient(&pool, full, soap, 20.0, "g").await.unwrap();
    insert_recipe_ingredient(&pool, bare, soda, 5.0, "g").await.unwrap();
    insert_step(&pool, full, 1, "Mélanger").await.unwrap();
    insert_step(&pool, full, 2, "Chauffer").await.unwrap();
    insert_step(&pool, full, 3, "Verser").await.unwrap();
    let catalog = SqliteLaundryCatalog::new(pool);

    let laundries = catalog.list_laundries().await.unwrap();

    assert_eq!(laundries.len(), 1);
    let recipes = &laundries[0].recipes;
    let summary: Vec<(i64, &str, u32, u32)> = recipes
        .iter()
        .map(|r| (r.id.0, r.label.as_str(), r.ingredient_count, r.step_count))
        .collect();
    assert_eq!(
        summary,
        vec![(full, "Complète", 2, 3), (bare, "Sans étape", 1, 0)]
    );
}

#[tokio::test]
async fn should_return_empty_list_when_nothing_is_published() {
    let catalog = SqliteLaundryCatalog::new(migrated_pool().await);

    let laundries = catalog.list_laundries().await.unwrap();

    assert!(laundries.is_empty());
}
