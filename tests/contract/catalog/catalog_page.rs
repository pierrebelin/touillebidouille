use super::*;

fn html(reply: &Reply) -> String {
    String::from_utf8(reply.body.clone()).expect("utf-8 body")
}

fn position(page: &str, needle: &str) -> usize {
    page.find(needle).unwrap_or_else(|| panic!("`{needle}` absent de la page : {page}"))
}

#[tokio::test]
async fn should_list_laundries_with_description_and_recipe_links_when_catalog_has_complete_recipes() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive au savon", Some("Douce")).await;
    let base = insert_complete_recipe(&pool, laundry, "Base").await;
    let express = insert_complete_recipe(&pool, laundry, "Express").await;

    let reply = get(web_app(pool), "/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let content_type = reply.headers.get("content-type").expect("content-type").to_str().unwrap();
    assert!(content_type.starts_with("text/html"), "content-type : {content_type}");
    let page = html(&reply);
    let name = position(&page, "Lessive au savon");
    let description = position(&page, "Douce");
    let base_link = position(&page, &format!("href=\"/recettes/{base}\""));
    let express_link = position(&page, &format!("href=\"/recettes/{express}\""));
    assert!(page.contains(">Base<"));
    assert!(page.contains(">Express<"));
    assert!(name < description && description < base_link && base_link < express_link);
}

#[tokio::test]
async fn should_list_laundries_in_creation_order_when_catalog_has_several() {
    let pool = migrated_pool().await;
    let first = insert_laundry(&pool, "Lessive première", None).await;
    insert_complete_recipe(&pool, first, "Un").await;
    let second = insert_laundry(&pool, "Lessive deuxième", None).await;
    insert_complete_recipe(&pool, second, "Deux").await;
    let third = insert_laundry(&pool, "Lessive troisième", None).await;
    insert_complete_recipe(&pool, third, "Trois").await;

    let reply = get(web_app(pool), "/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = html(&reply);
    let first = position(&page, "Lessive première");
    let second = position(&page, "Lessive deuxième");
    let third = position(&page, "Lessive troisième");
    assert!(first < second && second < third);
}

#[tokio::test]
async fn should_hide_laundry_when_it_has_no_complete_recipe() {
    let pool = migrated_pool().await;
    let visible = insert_laundry(&pool, "Lessive visible", None).await;
    insert_complete_recipe(&pool, visible, "Base").await;
    let hidden = insert_laundry(&pool, "Lessive sans étape", None).await;
    sqlx::query(
        "INSERT INTO recipes (laundry_id, label, yield_quantity, yield_unit) \
         VALUES (?, 'Incomplète', 2.0, 'litre')",
    )
    .bind(hidden)
    .execute(&pool)
    .await
    .expect("incomplete recipe inserted");

    let reply = get(web_app(pool), "/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = html(&reply);
    assert!(page.contains("Lessive visible"));
    assert!(!page.contains("Lessive sans étape"));
    assert!(!page.contains("Incomplète"));
}

#[tokio::test]
async fn should_omit_description_when_it_is_only_whitespace() {
    let pool = migrated_pool().await;
    let blank = insert_laundry(&pool, "Lessive muette", Some("\t  ")).await;
    insert_complete_recipe(&pool, blank, "Base").await;
    let described = insert_laundry(&pool, "Lessive bavarde", Some("Douce")).await;
    insert_complete_recipe(&pool, described, "Express").await;

    let reply = get(web_app(pool), "/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = html(&reply);
    assert_eq!(page.matches("class=\"description\"").count(), 1, "page : {page}");
    assert!(position(&page, "class=\"description\"") > position(&page, "Lessive bavarde"));
}

#[tokio::test]
async fn should_trim_name_and_label_edges_when_stored_with_spaces() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "  Lessive bord  ", None).await;
    insert_complete_recipe(&pool, laundry, "Base  ").await;

    let reply = get(web_app(pool), "/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = html(&reply);
    assert!(page.contains(">Lessive bord<"), "page : {page}");
    assert!(page.contains(">Base<"), "page : {page}");
}

#[tokio::test]
async fn should_escape_markup_when_laundry_name_contains_html() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "<b>Gras</b>", None).await;
    insert_complete_recipe(&pool, laundry, "Base").await;

    let reply = get(web_app(pool), "/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = html(&reply);
    assert!(page.contains("&lt;b&gt;"), "page : {page}");
    assert!(!page.contains("<b>Gras"), "page : {page}");
}

#[tokio::test]
async fn should_declare_mobile_viewport_when_page_is_served() {
    let pool = migrated_pool().await;
    let laundry = insert_laundry(&pool, "Lessive mobile", None).await;
    insert_complete_recipe(&pool, laundry, "Base").await;

    let reply = get(web_app(pool), "/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = html(&reply);
    assert!(page.contains("name=\"viewport\""), "page : {page}");
    assert!(page.contains("content=\"width=device-width, initial-scale=1\""), "page : {page}");
}

#[tokio::test]
async fn should_show_no_laundry_message_when_catalog_is_empty() {
    let pool = migrated_pool().await;

    let reply = get(web_app(pool), "/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = html(&reply);
    assert!(
        page.contains("Aucune lessive n&#39;est encore disponible")
            || page.contains("Aucune lessive n'est encore disponible"),
        "page : {page}"
    );
}

#[tokio::test]
async fn should_show_no_laundry_message_when_no_laundry_is_visible() {
    let pool = migrated_pool().await;
    let hidden = insert_laundry(&pool, "Lessive sans étape", None).await;
    sqlx::query(
        "INSERT INTO recipes (laundry_id, label, yield_quantity, yield_unit) \
         VALUES (?, 'Incomplète', 2.0, 'litre')",
    )
    .bind(hidden)
    .execute(&pool)
    .await
    .expect("incomplete recipe inserted");

    let reply = get(web_app(pool), "/").await;

    assert_eq!(reply.status, StatusCode::OK);
    let page = html(&reply);
    assert!(
        page.contains("Aucune lessive n&#39;est encore disponible")
            || page.contains("Aucune lessive n'est encore disponible"),
        "page : {page}"
    );
    assert!(!page.contains("Lessive sans étape"), "page : {page}");
}
