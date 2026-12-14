use super::*;

#[tokio::test]
async fn should_store_laundry_when_recipe_is_complete() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive maison", Some("Douce"))
        .await
        .unwrap();
    let recipe = insert_recipe(&pool, laundry, "Classique", 2.5, "litre")
        .await
        .unwrap();
    let ingredient = insert_ingredient(&pool, "ingredient-test").await;
    insert_recipe_ingredient(&pool, recipe, ingredient, 30.0, "g")
        .await
        .unwrap();
    insert_step(&pool, recipe, 1, "Mélanger").await.unwrap();

    let stored: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM recipe_steps WHERE recipe_id = ?")
        .bind(recipe)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(stored.0, 1);
}

#[tokio::test]
async fn should_store_laundry_when_name_differs_by_a_letter() {
    let pool = migrated_pool().await;
    insert_laundry(&pool, "Lessive Écologique", None)
        .await
        .unwrap();

    let result = insert_laundry(&pool, "Lessive économique", None).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn should_store_recipe_when_accent_insensitive_label_is_used_in_another_laundry() {
    let pool = migrated_pool().await;
    let first = insert_laundry(&pool, "Première", None).await.unwrap();
    let second = insert_laundry(&pool, "Seconde", None).await.unwrap();
    insert_recipe(&pool, first, "À froid", 1.0, "litre")
        .await
        .unwrap();

    let result = insert_recipe(&pool, second, "a froid", 1.0, "litre").await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn should_refuse_laundry_when_name_differs_only_by_case_and_spaces() {
    let pool = migrated_pool().await;
    insert_laundry(&pool, "Lessive Maison", None).await.unwrap();

    let result = insert_laundry(&pool, "  lessive maison ", None).await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_laundry_when_name_is_blank() {
    let pool = migrated_pool().await;
    insert_laundry(&pool, "Témoin", None).await.unwrap();

    let result = insert_laundry(&pool, "   ", None).await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_laundry_when_name_exceeds_128_characters() {
    let pool = migrated_pool().await;
    insert_laundry(&pool, "Témoin", None).await.unwrap();

    let result = insert_laundry(&pool, &"a".repeat(129), None).await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_laundry_when_description_exceeds_2048_characters() {
    let pool = migrated_pool().await;
    insert_laundry(&pool, "Témoin", None).await.unwrap();

    let result = insert_laundry(&pool, "Lessive", Some(&"a".repeat(2049))).await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_recipe_when_label_already_used_in_same_laundry() {
    let pool = migrated_pool().await;
    let (laundry, _) = laundry_with_recipe(&pool).await;

    let result = insert_recipe(&pool, laundry, " classique ", 1.0, "litre").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_store_recipe_when_label_used_in_another_laundry() {
    let pool = migrated_pool().await;
    laundry_with_recipe(&pool).await;
    let other = insert_laundry(&pool, "Autre lessive", None).await.unwrap();

    let result = insert_recipe(&pool, other, "Classique", 1.0, "litre").await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn should_refuse_recipe_when_label_is_blank() {
    let pool = migrated_pool().await;
    let (laundry, _) = laundry_with_recipe(&pool).await;

    let result = insert_recipe(&pool, laundry, "   ", 1.0, "litre").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_recipe_when_label_exceeds_128_characters() {
    let pool = migrated_pool().await;
    let (laundry, _) = laundry_with_recipe(&pool).await;

    let result = insert_recipe(&pool, laundry, &"a".repeat(129), 1.0, "litre").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_recipe_when_yield_is_not_positive() {
    let pool = migrated_pool().await;
    let (laundry, _) = laundry_with_recipe(&pool).await;

    let zero = insert_recipe(&pool, laundry, "Zéro", 0.0, "litre").await;
    let negative = insert_recipe(&pool, laundry, "Négatif", -1.0, "litre").await;

    assert!(zero.is_err());
    assert!(negative.is_err());
}

#[tokio::test]
async fn should_refuse_recipe_when_wash_yield_is_not_whole() {
    let pool = migrated_pool().await;
    let (laundry, _) = laundry_with_recipe(&pool).await;

    let fractional = insert_recipe(&pool, laundry, "Lavages", 40.5, "wash").await;
    let whole = insert_recipe(&pool, laundry, "Lavages entiers", 40.0, "wash").await;

    assert!(fractional.is_err());
    assert!(whole.is_ok());
}

#[tokio::test]
async fn should_refuse_ingredient_when_absent_from_referential() {
    let pool = migrated_pool().await;
    let (_, recipe) = laundry_with_recipe(&pool).await;

    let result = insert_recipe_ingredient(&pool, recipe, 999_999, 10.0, "g").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_ingredient_when_quantity_is_not_positive() {
    let pool = migrated_pool().await;
    let (_, recipe) = laundry_with_recipe(&pool).await;
    let ingredient = insert_ingredient(&pool, "ingredient-test").await;

    let zero = insert_recipe_ingredient(&pool, recipe, ingredient, 0.0, "g").await;
    let negative = insert_recipe_ingredient(&pool, recipe, ingredient, -5.0, "g").await;

    assert!(zero.is_err());
    assert!(negative.is_err());
}

#[tokio::test]
async fn should_refuse_ingredient_when_unit_is_unknown() {
    let pool = migrated_pool().await;
    let (_, recipe) = laundry_with_recipe(&pool).await;
    let ingredient = insert_ingredient(&pool, "ingredient-test").await;

    let result = insert_recipe_ingredient(&pool, recipe, ingredient, 10.0, "parsec").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_ingredient_when_already_in_recipe() {
    let pool = migrated_pool().await;
    let (_, recipe) = laundry_with_recipe(&pool).await;
    let ingredient = insert_ingredient(&pool, "ingredient-test").await;
    insert_recipe_ingredient(&pool, recipe, ingredient, 10.0, "g")
        .await
        .unwrap();

    let result = insert_recipe_ingredient(&pool, recipe, ingredient, 20.0, "g").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_ingredient_when_recipe_already_has_128() {
    let pool = migrated_pool().await;
    let (_, recipe) = laundry_with_recipe(&pool).await;
    let mut ids = Vec::new();
    for i in 0..129 {
        ids.push(insert_ingredient(&pool, &format!("ingredient-{i}")).await);
    }
    for id in &ids[..128] {
        insert_recipe_ingredient(&pool, recipe, *id, 1.0, "g")
            .await
            .unwrap();
    }

    let result = insert_recipe_ingredient(&pool, recipe, ids[128], 1.0, "g").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_ingredient_when_quantity_is_text() {
    let pool = migrated_pool().await;
    let (_, recipe) = laundry_with_recipe(&pool).await;
    let ingredient = insert_ingredient(&pool, "ingredient-test").await;

    let result = sqlx::query(
        "INSERT INTO recipe_ingredients (recipe_id, ingredient_id, quantity, unit) \
         VALUES (?, ?, 'deux', 'g')",
    )
    .bind(recipe)
    .bind(ingredient)
    .execute(&pool)
    .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_ingredient_move_when_target_recipe_already_has_128() {
    let pool = migrated_pool().await;
    let (laundry, source) = laundry_with_recipe(&pool).await;
    let target = insert_recipe(&pool, laundry, "Cible", 1.0, "litre")
        .await
        .unwrap();
    let mut ids = Vec::new();
    for i in 0..129 {
        ids.push(insert_ingredient(&pool, &format!("ingredient-{i}")).await);
    }
    for id in &ids[..128] {
        insert_recipe_ingredient(&pool, target, *id, 1.0, "g")
            .await
            .unwrap();
    }
    insert_recipe_ingredient(&pool, source, ids[128], 1.0, "g")
        .await
        .unwrap();

    let result = sqlx::query("UPDATE recipe_ingredients SET recipe_id = ? WHERE recipe_id = ?")
        .bind(target)
        .bind(source)
        .execute(&pool)
        .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_step_when_text_is_blank() {
    let pool = migrated_pool().await;
    let (_, recipe) = laundry_with_recipe(&pool).await;

    let result = insert_step(&pool, recipe, 1, "   ").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_step_when_text_exceeds_2048_characters() {
    let pool = migrated_pool().await;
    let (_, recipe) = laundry_with_recipe(&pool).await;

    let result = insert_step(&pool, recipe, 1, &"a".repeat(2049)).await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_step_when_position_already_used() {
    let pool = migrated_pool().await;
    let (_, recipe) = laundry_with_recipe(&pool).await;
    insert_step(&pool, recipe, 1, "Mélanger").await.unwrap();

    let result = insert_step(&pool, recipe, 1, "Remuer").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_laundry_when_name_differs_only_by_accented_capital() {
    let pool = migrated_pool().await;
    insert_laundry(&pool, "Lessive Écologique", None).await.unwrap();

    let result = insert_laundry(&pool, "lessive écologique", None).await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_laundry_when_name_differs_only_by_accents() {
    let pool = migrated_pool().await;
    insert_laundry(&pool, "Lessive Écologique", None).await.unwrap();

    let result = insert_laundry(&pool, "LESSIVE ECOLOGIQUE", None).await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_laundry_when_name_differs_only_by_ligature() {
    let pool = migrated_pool().await;
    insert_laundry(&pool, "Lessive Œuf", None).await.unwrap();
    let capital_pool = migrated_pool().await;
    insert_laundry(&capital_pool, "lessive oeuf", None).await.unwrap();

    let expanded = insert_laundry(&pool, "lessive oeuf", None).await;
    let capital = insert_laundry(&capital_pool, "LESSIVE ŒUF", None).await;

    assert!(expanded.is_err());
    assert!(capital.is_err());
}

#[tokio::test]
async fn should_refuse_laundry_when_name_differs_only_by_inner_spaces() {
    let pool = migrated_pool().await;
    insert_laundry(&pool, "Lessive Écologique", None).await.unwrap();

    let result = insert_laundry(&pool, "Lessive  écologique", None).await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_laundry_when_name_differs_only_by_edge_tab() {
    let pool = migrated_pool().await;
    insert_laundry(&pool, "Lessive Écologique", None).await.unwrap();

    let result = insert_laundry(&pool, "Lessive écologique\t", None).await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_laundry_when_name_is_only_unicode_whitespace() {
    let pool = migrated_pool().await;
    insert_laundry(&pool, "Témoin", None).await.unwrap();

    let tab = insert_laundry(&pool, "\t", None).await;
    let unicode = insert_laundry(&pool, "\u{00A0}\u{2009}", None).await;

    assert!(tab.is_err());
    assert!(unicode.is_err());
}

#[tokio::test]
async fn should_refuse_laundry_when_name_is_only_zero_width_characters() {
    let pool = migrated_pool().await;
    insert_laundry(&pool, "Témoin", None).await.unwrap();

    let result = insert_laundry(&pool, "\u{200B}\u{FEFF}", None).await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_laundry_rename_when_new_name_is_taken() {
    let pool = migrated_pool().await;
    insert_laundry(&pool, "Lessive Écologique", None).await.unwrap();
    let other = insert_laundry(&pool, "Autre lessive", None).await.unwrap();

    let result = sqlx::query("UPDATE laundries SET name = ? WHERE id = ?")
        .bind("lessive ecologique")
        .bind(other)
        .execute(&pool)
        .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_recipe_when_label_differs_only_by_accented_capital() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive maison", None).await.unwrap();
    insert_recipe(&pool, laundry, "À froid", 1.0, "litre")
        .await
        .unwrap();

    let result = insert_recipe(&pool, laundry, "à froid", 1.0, "litre").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_recipe_when_label_differs_only_by_accents() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive maison", None).await.unwrap();
    insert_recipe(&pool, laundry, "À froid", 1.0, "litre")
        .await
        .unwrap();

    let result = insert_recipe(&pool, laundry, "A froid", 1.0, "litre").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_recipe_when_label_is_only_unicode_whitespace() {
    let pool = migrated_pool().await;
    let (laundry, _) = laundry_with_recipe(&pool).await;

    let tab = insert_recipe(&pool, laundry, "\t", 1.0, "litre").await;
    let unicode = insert_recipe(&pool, laundry, "\u{00A0}\u{2009}", 1.0, "litre").await;

    assert!(tab.is_err());
    assert!(unicode.is_err());
}

#[tokio::test]
async fn should_refuse_step_when_text_is_only_a_tab() {
    let pool = migrated_pool().await;
    let (_, recipe) = laundry_with_recipe(&pool).await;

    let result = insert_step(&pool, recipe, 1, "\t").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_step_when_text_is_only_non_breaking_spaces() {
    let pool = migrated_pool().await;
    let (_, recipe) = laundry_with_recipe(&pool).await;

    let result = insert_step(&pool, recipe, 1, "\u{00A0}\u{00A0}").await;

    assert!(result.is_err());
}

#[tokio::test]
async fn should_refuse_step_update_when_new_text_is_blank() {
    let pool = migrated_pool().await;
    let (_, recipe) = laundry_with_recipe(&pool).await;
    insert_step(&pool, recipe, 1, "Mélanger").await.unwrap();

    let result =
        sqlx::query("UPDATE recipe_steps SET text = ? WHERE recipe_id = ? AND position = 1")
            .bind("\n")
            .bind(recipe)
            .execute(&pool)
            .await;

    assert!(result.is_err());
}
