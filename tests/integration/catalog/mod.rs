mod ingredient_referential;
mod publish_laundry;
mod sqlite_recipe;
mod sqlite_laundry_catalog;

use sqlx::SqlitePool;
use sqlx::sqlite::SqliteQueryResult;
use touillebidouille::adapters::sqlite::connect_in_memory;

pub async fn migrated_pool() -> SqlitePool {
    connect_in_memory().await.expect("migrations applied")
}

pub async fn insert_laundry(
    pool: &SqlitePool,
    name: &str,
    description: Option<&str>,
) -> Result<i64, sqlx::Error> {
    sqlx::query("INSERT INTO laundries (name, description) VALUES (?, ?) RETURNING id")
        .bind(name)
        .bind(description)
        .fetch_one(pool)
        .await
        .map(|row| sqlx::Row::get::<i64, _>(&row, 0))
}

pub async fn insert_recipe(
    pool: &SqlitePool,
    laundry_id: i64,
    label: &str,
    quantity: f64,
    unit: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO recipes (laundry_id, label, yield_quantity, yield_unit) \
         VALUES (?, ?, ?, ?) RETURNING id",
    )
    .bind(laundry_id)
    .bind(label)
    .bind(quantity)
    .bind(unit)
    .fetch_one(pool)
    .await
    .map(|row| sqlx::Row::get::<i64, _>(&row, 0))
}

pub async fn insert_ingredient(pool: &SqlitePool, name: &str) -> i64 {
    sqlx::query("INSERT INTO ingredients (name) VALUES (?) RETURNING id")
        .bind(name)
        .fetch_one(pool)
        .await
        .map(|row| sqlx::Row::get::<i64, _>(&row, 0))
        .expect("ingredient inserted")
}

pub async fn insert_recipe_ingredient(
    pool: &SqlitePool,
    recipe_id: i64,
    ingredient_id: i64,
    quantity: f64,
    unit: &str,
) -> Result<SqliteQueryResult, sqlx::Error> {
    sqlx::query(
        "INSERT INTO recipe_ingredients (recipe_id, ingredient_id, quantity, unit) \
         VALUES (?, ?, ?, ?)",
    )
    .bind(recipe_id)
    .bind(ingredient_id)
    .bind(quantity)
    .bind(unit)
    .execute(pool)
    .await
}

pub async fn insert_step(
    pool: &SqlitePool,
    recipe_id: i64,
    position: i64,
    text: &str,
) -> Result<SqliteQueryResult, sqlx::Error> {
    sqlx::query("INSERT INTO recipe_steps (recipe_id, position, text) VALUES (?, ?, ?)")
        .bind(recipe_id)
        .bind(position)
        .bind(text)
        .execute(pool)
        .await
}

/// Lessive et recette valides, point de départ des scénarios de refus.
pub async fn laundry_with_recipe(pool: &SqlitePool) -> (i64, i64) {
    let laundry = insert_laundry(pool, "Lessive maison", None)
        .await
        .expect("laundry inserted");
    let recipe = insert_recipe(pool, laundry, "Classique", 2.0, "litre")
        .await
        .expect("recipe inserted");
    (laundry, recipe)
}
