use super::*;
use serde_json::{Value, json};

async fn insert_precaution(pool: &SqlitePool, text: &str) -> i64 {
    sqlx::query("INSERT INTO precautions (text) VALUES (?) RETURNING id")
        .bind(text)
        .fetch_one(pool)
        .await
        .map(|row| sqlx::Row::get::<i64, _>(&row, 0))
        .expect("precaution inserted")
}

/// [RM catalog/RM-09]
#[tokio::test]
async fn should_return_200_with_recipe_and_precautions_when_recipe_is_published() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive maison", None).await;
    let recipe = insert_complete_recipe(&pool, laundry, "Classique").await;
    let ingredient: i64 = sqlx::query_scalar("SELECT ingredient_id FROM recipe_ingredients WHERE recipe_id = ?")
        .bind(recipe)
        .fetch_one(&pool)
        .await
        .unwrap();
    let gloves = insert_precaution(&pool, "Porter des gants").await;
    sqlx::query("INSERT INTO ingredient_precautions (ingredient_id, precaution_id) VALUES (?, ?)")
        .bind(ingredient)
        .bind(gloves)
        .execute(&pool)
        .await
        .unwrap();

    let reply = get(app(pool), &format!("/recipes/{recipe}")).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.headers.get("authorization").is_none());
    assert!(reply.headers.get("www-authenticate").is_none());
    let body: Value = serde_json::from_slice(&reply.body).unwrap();
    assert_eq!(
        body,
        json!({
            "id": recipe,
            "laundry": { "id": laundry, "name": "Lessive maison" },
            "label": "Classique",
            "yield": { "quantity": 2.0, "unit": "litre" },
            "ingredients": [
                { "id": ingredient, "name": "Ingrédient de Classique", "quantity": 10.0, "unit": "g" }
            ],
            "steps": ["Mélanger"],
            "precautions": [{ "id": gloves, "text": "Porter des gants" }]
        })
    );
}

/// [RM catalog/RM-08]
#[tokio::test]
async fn should_serialize_wash_yield_as_integer_when_unit_is_wash() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive maison", None).await;
    let recipe = insert_complete_recipe(&pool, laundry, "Classique").await;
    sqlx::query("UPDATE recipes SET yield_quantity = 10, yield_unit = 'wash' WHERE id = ?")
        .bind(recipe)
        .execute(&pool)
        .await
        .unwrap();

    let reply = get(app(pool), &format!("/recipes/{recipe}")).await;

    assert_eq!(reply.status, StatusCode::OK);
    let text = String::from_utf8(reply.body).unwrap();
    assert!(text.contains(r#""yield":{"quantity":10,"unit":"wash"}"#), "{text}");
}

/// [RM catalog/RM-04]
#[tokio::test]
async fn should_return_404_when_recipe_does_not_exist() {
    let pool = migrated_pool().await;

    let reply = get(app(pool), "/recipes/999").await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

/// [RM catalog/RM-04]
#[tokio::test]
async fn should_return_404_when_recipe_is_incomplete() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive maison", None).await;
    let recipe = insert_complete_recipe(&pool, laundry, "Classique").await;
    sqlx::query("DELETE FROM recipe_steps WHERE recipe_id = ?")
        .bind(recipe)
        .execute(&pool)
        .await
        .unwrap();

    let reply = get(app(pool), &format!("/recipes/{recipe}")).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

/// [RM catalog/RM-04]
#[tokio::test]
async fn should_return_404_when_recipe_id_is_not_a_number() {
    let pool = migrated_pool().await;

    let reply = get(app(pool), "/recipes/abc").await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}
