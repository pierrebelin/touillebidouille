mod catalog_page;
mod laundries_endpoint;
mod recipe_endpoint;
mod recipe_page;

use axum::Router;
use leptos::config::LeptosOptions;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use sqlx::SqlitePool;
use touillebidouille::adapters::http::router;
use touillebidouille::adapters::sqlite::{SqliteLaundryCatalog, connect_in_memory};
use tower::ServiceExt;

pub async fn migrated_pool() -> SqlitePool {
    connect_in_memory().await.expect("migrations applied")
}

/// Routeur de production branché sur le catalogue SQLite du pool.
pub fn app(pool: SqlitePool) -> Router {
    router(SqliteLaundryCatalog::new(pool))
}

/// Application web branchée sur le catalogue SQLite du pool ; options par builder, sans fichier de configuration.
pub fn web_app(pool: SqlitePool) -> Router {
    let options = LeptosOptions::builder().output_name("touillebidouille").build();
    touillebidouille::adapters::web::app(SqliteLaundryCatalog::new(pool), options)
}

pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
}

pub async fn get(app: Router, uri: &str) -> Reply {
    let response = app
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .expect("response");
    let status = response.status();
    let headers = response.headers().clone();
    let body = response.into_body().collect().await.unwrap().to_bytes().to_vec();
    Reply { status, headers, body }
}

pub async fn insert_laundry(pool: &SqlitePool, name: &str, description: Option<&str>) -> i64 {
    let row = sqlx::query("INSERT INTO laundries (name, description) VALUES (?, ?) RETURNING id")
        .bind(name)
        .bind(description)
        .fetch_one(pool)
        .await
        .expect("laundry inserted");
    sqlx::Row::get::<i64, _>(&row, 0)
}

/// Recette complète : un ingrédient et une étape.
pub async fn insert_complete_recipe(pool: &SqlitePool, laundry_id: i64, label: &str) -> i64 {
    let row = sqlx::query(
        "INSERT INTO recipes (laundry_id, label, yield_quantity, yield_unit) \
         VALUES (?, ?, 2.0, 'litre') RETURNING id",
    )
    .bind(laundry_id)
    .bind(label)
    .fetch_one(pool)
    .await
    .expect("recipe inserted");
    let recipe_id = sqlx::Row::get::<i64, _>(&row, 0);
    let ingredient = sqlx::query("INSERT INTO ingredients (name) VALUES (?) RETURNING id")
        .bind(format!("Ingrédient de {label}"))
        .fetch_one(pool)
        .await
        .expect("ingredient inserted");
    let ingredient_id = sqlx::Row::get::<i64, _>(&ingredient, 0);
    sqlx::query(
        "INSERT INTO recipe_ingredients (recipe_id, ingredient_id, quantity, unit) \
         VALUES (?, ?, 10.0, 'g')",
    )
    .bind(recipe_id)
    .bind(ingredient_id)
    .execute(pool)
    .await
    .expect("recipe ingredient inserted");
    sqlx::query("INSERT INTO recipe_steps (recipe_id, position, text) VALUES (?, 1, 'Mélanger')")
        .bind(recipe_id)
        .execute(pool)
        .await
        .expect("step inserted");
    recipe_id
}
