use std::sync::Arc;

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use leptos::config::LeptosOptions;
use leptos::prelude::*;
use leptos::tachys::view::RenderHtml;

use crate::application::catalog::ListLaundries;
use crate::domain::catalog::{Laundry, LaundryCatalog, RecipeSummary};

/// État de la page : cas d'usage et chemin de la feuille de style.
pub struct CatalogState<C: LaundryCatalog> {
    pub use_case: ListLaundries<C>,
    pub stylesheet: String,
}

struct RecipeLink {
    href: String,
    label: String,
}

struct LaundryCard {
    name: String,
    description: Option<String>,
    recipes: Vec<RecipeLink>,
}

impl From<RecipeSummary> for RecipeLink {
    fn from(recipe: RecipeSummary) -> Self {
        Self { href: format!("/recettes/{}", recipe.id.0), label: recipe.label.trim().to_string() }
    }
}

impl From<Laundry> for LaundryCard {
    fn from(laundry: Laundry) -> Self {
        Self {
            name: laundry.name.trim().to_string(),
            description: laundry
                .description
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty()),
            recipes: laundry.recipes.into_iter().map(RecipeLink::from).collect(),
        }
    }
}

pub async fn page<C: LaundryCatalog + Send + Sync + 'static>(
    State(state): State<Arc<CatalogState<C>>>,
) -> Response {
    match state.use_case.execute().await {
        Ok(laundries) => {
            let cards: Vec<LaundryCard> = laundries.into_iter().map(LaundryCard::from).collect();
            Html(render(&state.stylesheet, cards)).into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub fn stylesheet_path(options: &LeptosOptions) -> String {
    format!("/{}/{}.css", options.site_pkg_dir, options.output_name)
}

pub async fn stylesheet() -> Response {
    ([(header::CONTENT_TYPE, "text/css")], include_str!("../../../style/main.css")).into_response()
}

fn render(stylesheet: &str, cards: Vec<LaundryCard>) -> String {
    let content = if cards.is_empty() {
        view! { <p class="empty">"Aucune lessive n'est encore disponible"</p> }.into_any()
    } else {
        laundry_list(cards).into_any()
    };
    let page = view! {
        <html lang="fr">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>"Touillebidouille"</title>
                <link rel="stylesheet" href=stylesheet.to_string()/>
            </head>
            <body>
                <main>
                    <h1>"Lessives"</h1>
                    {content}
                </main>
            </body>
        </html>
    };
    format!("<!DOCTYPE html>{}", page.to_html())
}

fn laundry_list(cards: Vec<LaundryCard>) -> impl IntoView {
    let items = cards
        .into_iter()
        .map(|card| {
            let description = card.description.map(|text| view! { <p class="description">{text}</p> });
            let recipes = card
                .recipes
                .into_iter()
                .map(|recipe| view! { <li><a href=recipe.href>{recipe.label}</a></li> })
                .collect_view();
            view! {
                <li class="laundry">
                    <h2>{card.name}</h2>
                    {description}
                    <ul class="recipes">{recipes}</ul>
                </li>
            }
        })
        .collect_view();
    view! { <ul class="laundries">{items}</ul> }
}
