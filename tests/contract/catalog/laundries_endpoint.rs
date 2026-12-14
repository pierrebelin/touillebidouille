use super::*;
use serde_json::{Value, json};

#[tokio::test]
async fn should_return_200_with_visible_laundries_when_catalog_is_published() {
    let pool = migrated_pool().await;
    let first = insert_laundry(&pool, "Lessive maison", None).await;
    let first_recipe = insert_complete_recipe(&pool, first, "Classique").await;
    let second = insert_laundry(&pool, "Lessive douce", Some("Pour les peaux sensibles")).await;
    let second_recipe = insert_complete_recipe(&pool, second, "Douce").await;
    insert_laundry(&pool, "Sans recette", Some("Invisible")).await;

    let reply = get(app(pool), "/laundries").await;

    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.headers.get("authorization").is_none());
    assert!(reply.headers.get("www-authenticate").is_none());
    let body: Value = serde_json::from_slice(&reply.body).unwrap();
    assert_eq!(
        body,
        json!([
            {
                "id": first,
                "name": "Lessive maison",
                "description": null,
                "recipes": [{ "id": first_recipe, "label": "Classique" }]
            },
            {
                "id": second,
                "name": "Lessive douce",
                "description": "Pour les peaux sensibles",
                "recipes": [{ "id": second_recipe, "label": "Douce" }]
            }
        ])
    );
}

#[tokio::test]
async fn should_return_200_with_empty_array_when_nothing_is_published() {
    let pool = migrated_pool().await;

    let reply = get(app(pool), "/laundries").await;

    assert_eq!(reply.status, StatusCode::OK);
    let body: Value = serde_json::from_slice(&reply.body).unwrap();
    assert_eq!(body, json!([]));
}

#[tokio::test]
async fn should_return_500_when_catalog_storage_fails() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive maison", None).await;
    insert_complete_recipe(&pool, laundry, "Classique").await;
    let router = app(pool.clone());
    pool.close().await;

    let reply = get(router, "/laundries").await;

    assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
}
