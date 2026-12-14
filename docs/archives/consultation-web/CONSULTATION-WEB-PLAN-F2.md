# CONSULTATION-WEB-PLAN-F2 — Page catalogue — ✅ DONE (2026-12-14)

> Lot F2 du plan `CONSULTATION-WEB-PLAN.md`. Spec : `todo/consultation-web/SPEC-consultation-web.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** le détail ; **Cycles** les tests, chemins et ordre des cycles TDD.

## Intention <!-- kit:intent -->

Un visiteur ouvre `/` dans son navigateur et voit les lessives visibles, leur description et le libellé de leurs recettes, ou un message si le catalogue est vide ; l'application web Leptos est rendue par le serveur puis hydratée (CU-05). **RM** : RM-02, RM-04, RM-17, RM-18 | **CU** : CU-05

## Conception <!-- kit:design -->

| Point | Decision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-10, APP-04, APP-05, PERF-01 |
| Owning aggregate | `Laundry` (modèle de lecture) via `ListLaundries`, inchangés ; `adapters::web` traduit en vue et en HTML, sans règle de visibilité propre |
| Invariants | RM-02, RM-04 : `Laundry::visible` filtre déjà ; conséquence : la page n'en refiltre aucune |
| Consistency | lecture seule, sans cache (RM-10) |
| Events | N/A — lecture seule |
| Access cost | 1 appel `list_laundries` par rendu de page (même coût que `GET /laundries`) ; APP-05 : lecture non paginée héritée de CU-03, catalogue édité à la main, pagination hors périmètre (spec §10) |

## Décisions <!-- kit:decisions -->

### ADR-004 — Interface web Leptos rendue par le serveur puis hydratée, dans le serveur axum
Choice : Leptos 0.8 (`leptos`, `leptos_router`, `leptos_meta`, `leptos_axum`) ; le crate porte deux features — `ssr` par défaut (serveur, binaire, tests) et `hydrate` (bibliothèque wasm construite par cargo-leptos) ; les pages appellent les cas d'usage par des fonctions serveur ; les routes Leptos sont fusionnées au routeur axum existant.
Why : navigation et futurs filtres sans rechargement (décision utilisateur 2026-12-14), première page affichée immédiatement sur téléphone, un seul langage, pages testées par `cargo test`.
Rejected : HTML serveur + htmx (choix utilisateur) ; application JS appelant l'API JSON (mise en forme hors de Rust, second outillage) ; Leptos en CSR seul (page blanche au chargement, tests en navigateur).
Consequences : `axum`, `tokio`, `sqlx`, `leptos_axum` et les modules `adapters::http`, `adapters::sqlite` sont derrière `ssr` ; tout code de `domain`, `application` et `adapters::web` compile aussi pour `wasm32-unknown-unknown` ; le global green construit la cible `hydrate` ; l'API JSON reste le contrat des clients non navigateur.
Links : T2, CU-05, CU-06

### Fonctions serveur liées au catalogue SQLite concret
Choice : les fonctions serveur lisent dans le contexte Leptos un `ListLaundries<SqliteLaundryCatalog>` (puis `GetRecipe<…>` en F3) fourni par le routeur web.
Why : `LaundryCatalog` renvoie des `impl Future`, non utilisable en objet de trait ; une fonction serveur ne peut pas être générique.
Rejected : réécrire le port en `async_trait` (change le domaine pour un adaptateur) ; contexte générique (impossible pour `#[server]`).
Links : CU-05

- Fonctions serveur déclarées en GET (`#[server(input = GetUrl)]`) : le serveur reste en lecture seule, GET uniquement, comme le fixe ADR-002 de CREATION-LESSIVE (revue 2026-12-14).
- Rendu `SsrMode::Async` sur les pages : le HTML complet part en une réponse, lisible avant hydratation et assertable en test de contrat.
- `LaundryCard` est la vue sérialisée : description faite uniquement de blancs → absente (Q3 de la spec, `user decision to validate`) ; nom et libellé tels que saisis, blancs de bord retirés par `str::trim` dans `From<Laundry>` (Q6, revue 2026-12-14).
- `SqliteLaundryCatalog` reçoit `#[derive(Clone)]` (il ne porte qu'un `SqlitePool`, clonage bon marché) : le routeur JSON et le routeur web en partagent un (revue 2026-12-14).
- Une seule composition : `adapters::web::app(catalog, options)` fusionne routeur JSON et routeur web ; `main.rs` et le fixture de contrat l'appellent tous deux. `get_configuration(None)` est réservé à `main.rs` (il lit les variables `LEPTOS_*` de cargo-leptos) ; le fixture construit `LeptosOptions::builder().output_name("touillebidouille").build()` (revue 2026-12-14).
- RM-17 : coquille avec `<meta name="viewport" content="width=device-width, initial-scale=1">` et `style/main.css` sans largeur fixe ; le contrôle visuel sur téléphone reste une validation manuelle.
- Échappement : Leptos échappe tout texte inséré ; un test le fige.
- Hydratation (navigation sans rechargement) : validée à la main avec `cargo leptos watch`, aucun test navigateur.
- `Cargo.lock` : verrou régénéré par l'ajout des dépendances Leptos dans `Cargo.toml`, à isoler au commit du lot.

## Test policy and scopes <!-- kit:test-policy -->

**Politique** : contrat = routeur de production (`web_app(pool)` → `adapters::web::app`) sur base en mémoire migrée, statut et texte du HTML rendu ; insertions par les aides de `tests/contract/catalog/mod.rs`. Étiquette : `/// [RM catalog/RM-xx]` au-dessus de `#[tokio::test]`.

**IT regression scope** : `cargo test --test integration catalog::` (aucun changement attendu). Racines : `tests/integration/catalog/`.

**Global green scope** : `cargo build --all-targets` ; `cargo test --test unit` ; `cargo test --test integration` ; `cargo test --test contract` ; `cargo build --lib --target wasm32-unknown-unknown --no-default-features --features hydrate`.

**E2E** : omis — consultation sans cycle de vie.

## Éléments de code <!-- kit:code-elements -->

### Build

**`Cargo.toml`** — _modified_
- `[lib] crate-type = ["cdylib", "rlib"]` ; `[[bin]] name = "touillebidouille", required-features = ["ssr"]`.
- `[features]` `default = ["ssr"]` ; `ssr` = `dep:axum`, `dep:tokio`, `dep:sqlx`, `dep:leptos_axum`, `leptos/ssr`, `leptos_meta/ssr`, `leptos_router/ssr` ; `hydrate` = `leptos/hydrate`, `dep:wasm-bindgen`, `dep:console_error_panic_hook`.
- `[package.metadata.leptos]` : `output-name = "touillebidouille"`, `site-root = "target/site"`, `site-pkg-dir = "pkg"`, `style-file = "style/main.css"`, `site-addr = "127.0.0.1:3000"`, `bin-features = ["ssr"]`, `lib-features = ["hydrate"]`, `lib-default-features = false`.

**`style/main.css`** — _new_ : mise en page fluide, une colonne, texte lisible sans zoom.

### Adapters

**`adapters/mod.rs`** — _modified_ : `http` et `sqlite` sous `#[cfg(feature = "ssr")]` ; `pub mod web`.

**`adapters::web`** — _new_, `src/adapters/web/mod.rs`
- `shell(options: LeptosOptions) -> impl IntoView` : document HTML, viewport, feuille de style, `HydrationScripts`, `App`.
- `#[component] App()` : routeur Leptos, `/` → `CatalogPage`.
- `#[cfg(feature = "ssr")] web_router(catalog: SqliteLaundryCatalog, options: LeptosOptions) -> axum::Router` : routes Leptos (`generate_route_list(App)`, `leptos_routes_with_context` fournissant `Arc<ListLaundries<SqliteLaundryCatalog>>`), fonctions serveur, repli sur les fichiers `/pkg`.
- `#[cfg(feature = "ssr")] app(catalog: SqliteLaundryCatalog, options: LeptosOptions) -> axum::Router` : `router(catalog.clone()).merge(web_router(catalog, options))` — composition unique de production.

**`adapters::web::catalog`** — _new_, `src/adapters/web/catalog.rs`
- `LaundryCard { id: i64, name: String, description: Option<String>, recipes: Vec<RecipeLink> }`, `RecipeLink { id: i64, label: String }` — `Serialize`, `Deserialize`, `Clone` ; `From<Laundry>` sous `ssr`.
- `#[server(input = GetUrl)] list_catalog() -> Result<Vec<LaundryCard>, ServerFnError>` : contexte → `ListLaundries::execute` → cartes.
- `#[component] CatalogPage()` : `Resource` sur `list_catalog` ; vide → « Aucune lessive n'est encore disponible » ; sinon une section par lessive, lien `/recettes/{id}` par recette.

**`lib.rs`** — _modified_ : `#[cfg(feature = "hydrate")] #[wasm_bindgen] pub fn hydrate()` → `leptos::mount::hydrate_body(App)`.

**`main.rs`** — _modified_ : `get_configuration(None)` → `LeptosOptions` ; `adapters::web::app(SqliteLaundryCatalog::new(pool), options)` ; adresse issue de `BIND_ADDR` sinon `site_addr`.

**`SqliteLaundryCatalog`** — _modified_ : `#[derive(Clone)]`.

## Cycles

```json
{
 "declaratives": [
  "style/main.css — feuille de style mobile d'abord, une colonne, sans largeur fixe"
 ],
 "cycles": [
  {
   "id": "C1",
   "wave": 1,
   "behaviour": "Le catalogue s'affiche en HTML avec les lessives visibles, leur description et les liens vers leurs recettes",
   "rmcu": "RM-02, RM-04, RM-17 / CU-05",
   "steps": [
    "1. Un visiteur voit dans son navigateur les lessives visibles et le libellé de leurs recettes"
   ],
   "level": "contract",
   "skill": "tests-contract",
   "testClass": "catalog_page",
   "fixture": "catalog::web_app",
   "methods": [
    "catalog_page.should_list_laundries_with_description_and_recipe_links_when_catalog_has_complete_recipes",
    "catalog_page.should_list_laundries_in_creation_order_when_catalog_has_several",
    "catalog_page.should_hide_laundry_when_it_has_no_complete_recipe",
    "catalog_page.should_omit_description_when_it_is_only_whitespace",
    "catalog_page.should_trim_name_and_label_edges_when_stored_with_spaces",
    "catalog_page.should_escape_markup_when_laundry_name_contains_html",
    "catalog_page.should_declare_mobile_viewport_when_page_is_served"
   ],
   "full": [
    "tests/contract/catalog/catalog_page.rs (to create)",
    "tests/contract/catalog/mod.rs"
   ],
   "bounded": [],
   "observation": "GET / → 200, Content-Type text/html, texte du HTML",
   "scenarios": "« Lessive au savon » (description « Douce ») avec recettes « Base » puis « Express » → nom, « Douce », liens /recettes/{id} libellés « Base », « Express » dans cet ordre. Lessive sans étape → absente. Description « \\t  » → aucune balise de description. Nom « <b>Gras</b> » → texte « &lt;b&gt; », jamais la balise. Viewport : la balise meta name=viewport content=width=device-width, initial-scale=1. Nom « Lessive bord » précédé et suivi d'espaces, libellé « Base » suivi d'espaces → texte « >Lessive bord< » et « >Base< » sans blanc de bord. Fixture web_app : LeptosOptions par builder, jamais get_configuration.",
   "outOfScope": "catalogue vide (C2), page recette (F3)",
   "toCreate": [
    "src/adapters/web/mod.rs",
    "src/adapters/web/catalog.rs"
   ],
   "production": [
    "Cargo.toml",
    "src/lib.rs",
    "src/main.rs",
    "src/adapters/mod.rs",
    "src/adapters/sqlite/sqlite_laundry_catalog.rs",
    "src/adapters/web/mod.rs",
    "src/adapters/web/catalog.rs",
    "style/main.css"
   ],
   "ripple": [],
   "boundedGreen": [],
   "models": [
    "src/adapters/http/laundries.rs — vue LaundryBody construite depuis Laundry",
    "tests/contract/catalog/laundries_endpoint.rs — forme d'un test de contrat"
   ]
  },
  {
   "id": "C2",
   "wave": 2,
   "behaviour": "Un catalogue sans lessive visible affiche un message",
   "rmcu": "RM-18 / CU-05",
   "steps": [
    "2. Un catalogue sans lessive visible affiche un message"
   ],
   "level": "contract",
   "skill": "tests-contract",
   "testClass": "catalog_page",
   "fixture": "catalog::web_app",
   "methods": [
    "catalog_page.should_show_no_laundry_message_when_catalog_is_empty",
    "catalog_page.should_show_no_laundry_message_when_no_laundry_is_visible"
   ],
   "full": [
    "tests/contract/catalog/catalog_page.rs (new, created by C1)"
   ],
   "bounded": [],
   "observation": "GET / → 200, texte « Aucune lessive n'est encore disponible »",
   "scenarios": "Base migrée sans lessive ; puis une lessive dont la seule recette n'a pas d'étape.",
   "outOfScope": "page recette (F3)",
   "toCreate": [],
   "production": [
    "src/adapters/web/catalog.rs (new, created by C1)"
   ],
   "ripple": [],
   "boundedGreen": []
  }
 ]
}
```

## Hypothèses <!-- kit:assumptions -->

| # | Hypothèse | À valider par |
|---|------------|--------------------|
