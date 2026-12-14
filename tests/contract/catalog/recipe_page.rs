use super::*;

fn html(reply: &Reply) -> String {
    String::from_utf8(reply.body.clone()).expect("utf-8 body")
}

fn position(page: &str, needle: &str) -> usize {
    page.find(needle).unwrap_or_else(|| panic!("`{needle}` absent de la page : {page}"))
}

async fn ingredient_id(pool: &SqlitePool, name: &str) -> i64 {
    sqlx::query_scalar("SELECT id FROM ingredients WHERE name = ?")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap_or_else(|_| panic!("ingrédient `{name}` absent du référentiel"))
}

/// Précautions du référentiel migré portées par un ingrédient, lues en base.
async fn precautions_of(pool: &SqlitePool, name: &str) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT p.text FROM precautions p \
         JOIN ingredient_precautions ip ON ip.precaution_id = p.id \
         JOIN ingredients i ON i.id = ip.ingredient_id \
         WHERE i.name = ? ORDER BY p.id",
    )
    .bind(name)
    .fetch_all(pool)
    .await
    .expect("precautions read")
}

async fn insert_recipe(pool: &SqlitePool, laundry: i64, yield_quantity: f64, yield_unit: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO recipes (laundry_id, label, yield_quantity, yield_unit) VALUES (?, 'Base', ?, ?) RETURNING id",
    )
    .bind(laundry)
    .bind(yield_quantity)
    .bind(yield_unit)
    .fetch_one(pool)
    .await
    .expect("recipe inserted")
}

async fn add_ingredient(pool: &SqlitePool, recipe: i64, name: &str, quantity: f64, unit: &str) {
    let ingredient = ingredient_id(pool, name).await;
    sqlx::query("INSERT INTO recipe_ingredients (recipe_id, ingredient_id, quantity, unit) VALUES (?, ?, ?, ?)")
        .bind(recipe)
        .bind(ingredient)
        .bind(quantity)
        .bind(unit)
        .execute(pool)
        .await
        .expect("recipe ingredient inserted");
}

async fn add_step(pool: &SqlitePool, recipe: i64, position: i64, text: &str) {
    sqlx::query("INSERT INTO recipe_steps (recipe_id, position, text) VALUES (?, ?, ?)")
        .bind(recipe)
        .bind(position)
        .bind(text)
        .execute(pool)
        .await
        .expect("step inserted");
}

#[tokio::test]
async fn should_show_recipe_with_yield_dosages_and_ordered_steps_when_recipe_is_published() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive maison", None).await;
    let recipe = insert_recipe(&pool, laundry, 2.0, "litre").await;
    add_ingredient(&pool, recipe, "Cristaux de soude", 1.0, "cuillere_a_soupe").await;
    add_ingredient(&pool, recipe, "Percarbonate de soude", 1.5, "kg").await;
    add_step(&pool, recipe, 2, "Verser").await;
    add_step(&pool, recipe, 1, "Mélanger").await;

    let reply = get(web_app(pool), &format!("/recettes/{recipe}")).await;

    assert_eq!(reply.status, StatusCode::OK);
    let content_type = reply.headers.get("content-type").expect("content-type").to_str().unwrap();
    assert!(content_type.starts_with("text/html"), "content-type : {content_type}");
    let page = html(&reply);
    assert!(page.contains("2 litres"), "page : {page}");
    assert!(page.contains("1 c. à soupe"), "page : {page}");
    assert!(page.contains("1,5 kg"), "page : {page}");
    assert!(position(&page, "Mélanger") < position(&page, "Verser"), "page : {page}");
}

#[tokio::test]
async fn should_show_precautions_before_ingredients_when_recipe_has_precautions() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive maison", None).await;
    let recipe = insert_recipe(&pool, laundry, 2.0, "litre").await;
    add_ingredient(&pool, recipe, "Cristaux de soude", 1.0, "cuillere_a_soupe").await;
    add_ingredient(&pool, recipe, "Percarbonate de soude", 1.5, "kg").await;
    add_step(&pool, recipe, 1, "Mélanger").await;
    let expected = precautions_of(&pool, "Cristaux de soude").await;
    assert!(!expected.is_empty(), "le référentiel migré doit porter une précaution");

    let reply = get(web_app(pool), &format!("/recettes/{recipe}")).await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = html(&reply);
    let first_ingredient = position(&page, "Cristaux de soude");
    let yield_text = position(&page, "2 litres");
    for text in &expected {
        let precaution = position(&page, text);
        assert!(precaution < yield_text, "précaution `{text}` après le rendement : {page}");
        assert!(precaution < first_ingredient, "précaution `{text}` après les ingrédients : {page}");
    }
}

#[tokio::test]
async fn should_show_shared_precaution_once_when_ingredients_share_it() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive maison", None).await;
    let recipe = insert_recipe(&pool, laundry, 2.0, "litre").await;
    add_ingredient(&pool, recipe, "Cristaux de soude", 1.0, "cuillere_a_soupe").await;
    add_ingredient(&pool, recipe, "Percarbonate de soude", 1.5, "kg").await;
    add_step(&pool, recipe, 1, "Mélanger").await;
    let crystals = precautions_of(&pool, "Cristaux de soude").await;
    let percarbonate = precautions_of(&pool, "Percarbonate de soude").await;
    let shared: Vec<&String> = crystals.iter().filter(|text| percarbonate.contains(text)).collect();
    assert!(!shared.is_empty(), "les deux ingrédients du référentiel partagent une précaution");

    let reply = get(web_app(pool), &format!("/recettes/{recipe}")).await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = html(&reply);
    for text in shared {
        assert_eq!(page.matches(text.as_str()).count(), 1, "`{text}` doit paraître une fois : {page}");
    }
}

#[tokio::test]
async fn should_omit_safety_box_when_recipe_has_no_precaution() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive maison", None).await;
    let recipe = insert_recipe(&pool, laundry, 2.0, "litre").await;
    add_ingredient(&pool, recipe, "Bicarbonate de soude", 2.0, "g").await;
    add_step(&pool, recipe, 1, "Mélanger").await;
    assert!(precautions_of(&pool, "Bicarbonate de soude").await.is_empty());
    let all: Vec<String> = sqlx::query_scalar("SELECT text FROM precautions")
        .fetch_all(&pool)
        .await
        .unwrap();

    let reply = get(web_app(pool), &format!("/recettes/{recipe}")).await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = html(&reply);
    assert!(page.contains("Bicarbonate de soude"), "page : {page}");
    for text in all {
        assert!(!page.contains(&text), "`{text}` ne doit pas paraître : {page}");
    }
}

#[tokio::test]
async fn should_link_back_to_catalog_when_recipe_is_shown() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive maison", None).await;
    let recipe = insert_complete_recipe(&pool, laundry, "Classique").await;

    let reply = get(web_app(pool), &format!("/recettes/{recipe}")).await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = html(&reply);
    assert!(page.contains("href=\"/\""), "page : {page}");
}

fn assert_unavailable(reply: &Reply) {
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    let page = html(reply);
    let plain = page.replace("&#x27;", "'").replace("&#39;", "'");
    assert!(plain.contains("Cette recette n'existe pas ou n'est plus disponible"), "page : {page}");
    assert!(page.contains("href=\"/\""), "page : {page}");
}

#[tokio::test]
async fn should_show_unavailable_message_with_catalog_link_when_recipe_does_not_exist() {
    let pool = migrated_pool().await;

    let reply = get(web_app(pool), "/recettes/9999").await;

    assert_unavailable(&reply);
}

#[tokio::test]
async fn should_show_unavailable_message_when_recipe_has_no_step() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive maison", None).await;
    let recipe = insert_recipe(&pool, laundry, 2.0, "litre").await;
    add_ingredient(&pool, recipe, "Cristaux de soude", 1.0, "cuillere_a_soupe").await;

    let reply = get(web_app(pool), &format!("/recettes/{recipe}")).await;

    assert_unavailable(&reply);
}

#[tokio::test]
async fn should_show_unavailable_message_when_recipe_id_is_not_a_number() {
    let pool = migrated_pool().await;

    let reply = get(web_app(pool), "/recettes/abc").await;

    assert_unavailable(&reply);
}
