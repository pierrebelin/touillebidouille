use super::*;
use touillebidouille::adapters::sqlite::connect;

#[tokio::test]
async fn should_provide_seeded_ingredients_with_their_precautions_when_database_is_migrated() {
    let pool = migrated_pool().await;

    let mut precautions: Vec<String> = sqlx::query_scalar(
        "SELECT p.text FROM ingredients i \
         JOIN ingredient_precautions ip ON ip.ingredient_id = i.id \
         JOIN precautions p ON p.id = ip.precaution_id \
         WHERE lower(i.name) = 'cristaux de soude'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    precautions.sort();

    let mut expected = vec![
        "Porter des gants".to_string(),
        "Éviter le contact avec les yeux".to_string(),
        "Tenir hors de portée des enfants".to_string(),
    ];
    expected.sort();
    assert_eq!(precautions, expected);
}

#[tokio::test]
async fn should_create_and_migrate_file_database_when_it_does_not_exist() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "touillebidouille-{}-{nanos}.db",
        std::process::id()
    ));
    assert!(!path.exists());
    let url = format!("sqlite://{}", path.to_string_lossy().replace('\\', "/"));

    let pool = connect(&url).await.expect("database created and migrated");

    assert!(path.exists());
    let seeded: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM ingredients WHERE lower(name) = 'cristaux de soude'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(seeded, 1);

    pool.close().await;
    let _ = std::fs::remove_file(&path);
}
