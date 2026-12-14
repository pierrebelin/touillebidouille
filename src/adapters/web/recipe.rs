use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use leptos::prelude::*;
use leptos::tachys::view::RenderHtml;

use crate::adapters::french_writing::{write_dosage, write_yield};
use crate::application::catalog::GetRecipe;
use crate::domain::catalog::{CatalogError, LaundryCatalog, Recipe, RecipeId};

/// État de la page : cas d'usage et chemin de la feuille de style.
pub struct RecipeState<C: LaundryCatalog> {
    pub use_case: GetRecipe<C>,
    pub stylesheet: String,
}

struct IngredientLine {
    name: String,
    dosage: String,
}

/// Vue de la recette, déjà écrite à la française ; ni tri, ni filtre, ni dédoublonnage : le domaine les tient.
struct RecipeSheet {
    laundry_name: String,
    label: String,
    yield_text: String,
    precautions: Vec<String>,
    ingredients: Vec<IngredientLine>,
    steps: Vec<String>,
}

impl From<Recipe> for RecipeSheet {
    fn from(recipe: Recipe) -> Self {
        let precautions = recipe.precautions().into_iter().map(|p| p.text).collect();
        let yield_text = write_yield(&recipe.recipe_yield);
        Self {
            laundry_name: recipe.laundry_name.trim().to_string(),
            label: recipe.label.trim().to_string(),
            yield_text,
            precautions,
            ingredients: recipe
                .ingredients
                .into_iter()
                .map(|i| IngredientLine { dosage: write_dosage(i.quantity, i.unit), name: i.name })
                .collect(),
            steps: recipe.steps,
        }
    }
}

pub async fn page<C: LaundryCatalog + Send + Sync + 'static>(
    State(state): State<Arc<RecipeState<C>>>,
    Path(id): Path<String>,
) -> Response {
    let Ok(id) = id.parse::<i64>() else {
        return unavailable(&state.stylesheet);
    };
    match state.use_case.execute(RecipeId(id)).await {
        Ok(recipe) => Html(render(&state.stylesheet, RecipeSheet::from(recipe))).into_response(),
        Err(CatalogError::RecipeNotFound) => unavailable(&state.stylesheet),
        Err(CatalogError::Storage(_)) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

/// Message d'indisponibilité (RM-04, RM-19) : recette absente, incomplète ou mal désignée.
fn unavailable(stylesheet: &str) -> Response {
    let page = view! {
        <html lang="fr">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>"Recette indisponible"</title>
                <link rel="stylesheet" href=stylesheet.to_string()/>
            </head>
            <body>
                <main>
                    <p class="unavailable">"Cette recette n'existe pas ou n'est plus disponible"</p>
                    <p><a href="/">"Retour au catalogue"</a></p>
                </main>
            </body>
        </html>
    };
    (StatusCode::NOT_FOUND, Html(format!("<!DOCTYPE html>{}", page.to_html()))).into_response()
}

fn render(stylesheet: &str, sheet: RecipeSheet) -> String {
    let safety = (!sheet.precautions.is_empty()).then(|| {
        let items = sheet
            .precautions
            .into_iter()
            .map(|text| view! { <li>{text}</li> })
            .collect_view();
        view! {
            <aside class="safety">
                <h2>"Sécurité"</h2>
                <ul>{items}</ul>
            </aside>
        }
    });
    let ingredients = sheet
        .ingredients
        .into_iter()
        .map(|line| view! { <li><span class="dosage">{line.dosage}</span>" "<span class="name">{line.name}</span></li> })
        .collect_view();
    let steps = sheet.steps.into_iter().map(|text| view! { <li>{text}</li> }).collect_view();
    let title = sheet.label.clone();
    let page = view! {
        <html lang="fr">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>{title}</title>
                <link rel="stylesheet" href=stylesheet.to_string()/>
            </head>
            <body>
                <main>
                    <p class="laundry"><a href="/">"Catalogue"</a>" · "{sheet.laundry_name}</p>
                    <h1>{sheet.label}</h1>
                    {safety}
                    <p class="yield">"Pour "{sheet.yield_text}</p>
                    <h2>"Ingrédients"</h2>
                    <ul class="ingredients">{ingredients}</ul>
                    <h2>"Étapes"</h2>
                    <ol class="steps">{steps}</ol>
                </main>
            </body>
        </html>
    };
    format!("<!DOCTYPE html>{}", page.to_html())
}
