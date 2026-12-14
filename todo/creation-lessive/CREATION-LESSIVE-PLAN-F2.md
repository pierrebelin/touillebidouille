# CREATION-LESSIVE-PLAN-F2 — Consulter le catalogue des lessives — ✅ DONE (2026-12-14)

> Lot F2 du plan `CREATION-LESSIVE-PLAN.md`. Spec : `todo/creation-lessive/SPEC-creation-lessive.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** le détail ; **Cycles** les tests, chemins et ordre des cycles TDD.

## Intention <!-- kit:intent -->

Un visiteur, identifié ou non, consulte le catalogue : les lessives visibles avec leurs recettes complètes, par ordre de création (CU-03). **RM** : RM-02, RM-04, RM-10, RM-11 | **CU** : CU-03

## Conception <!-- kit:design -->

| Point | Decision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-06, DDD-09, DDD-10, DDD-11, APP-01, APP-02, APP-04, APP-05, PERF-01 |
| Owning aggregate | `Laundry` (modèle de lecture) possède la règle de visibilité ; `ListLaundries` lit puis filtre, sans règle propre |
| Invariants | RM-02 et RM-04 (cardinalités) : `Laundry::visible()` garde les recettes complètes, rien si aucune ; les règles de colonne sont garanties par le schéma de F1 → aucun contrôle de longueur, d'unité ni de doublon à la lecture. Ordre de création promis par le port → le cas d'usage ne trie pas |
| Consistency | requête pure, aucune écriture ; lecture directe en base, sans cache (RM-10) |
| Events | N/A — lecture seule |
| Access cost | 2 lectures (lessives ; recettes avec nombre d'ingrédients et d'étapes), indépendantes du nombre de lessives |

## Décisions <!-- kit:decisions -->

### ADR-002 — API HTTP axum en lecture seule, sans identification
Choice : `adapters::http` expose les cas d'usage par un routeur axum (`GET` uniquement) ; aucune authentification ni lecture de rôle.
Why : la publication passe par migration (ADR-001) et la consultation est ouverte à tous (Q12 de la spec, 2026-12-14).
Rejected : CLI (choix utilisateur : HTTP) ; en-tête de rôle ou jeton dès maintenant (aucune route d'écriture à protéger).
Consequences : toute route d'écriture future devra introduire le contrôle du rôle administrateur (RM-11) avant d'être exposée ; RM-11 tient tant qu'aucune route n'écrit.
Links : CU-03, CU-04, RM-10, RM-11

### Visibilité calculée dans le domaine, pas en SQL
Choice : l'adaptateur rend toutes les lessives avec, par recette, ses nombres d'ingrédients et d'étapes ; `Laundry::visible()` applique RM-02 et RM-04.
Why : APP-04 — la règle reste dans le domaine, testable sans base.
Rejected : filtre `WHERE EXISTS` dans la requête (règle métier dans l'adaptateur).
Links : RM-02, RM-04, CU-03

### Catalogue non paginé (exception APP-05)
Choice : `GET /laundries` rend tout le catalogue.
Why : catalogue écrit à la main par un administrateur, quelques dizaines de lessives.
Rejected : pagination (aucun besoin, contrat plus lourd).
Links : CU-03

- `Cargo.lock` est modifié par l'ajout des dépendances du lot (axum, tokio, tower…) ; à isoler au commit avec `Cargo.toml`.
- Ordre de création = ordre croissant des identifiants (`ORDER BY id`), promis par le contrat du port `LaundryCatalog`.
- Port générique (`ListLaundries<C: LaundryCatalog>`), pas de `dyn`. Le trait déclare `fn … -> impl Future<Output = …> + Send` (décision utilisateur 2026-12-14, relecture : axum exige un futur `Send`, non garanti par `async fn` de trait) ; les implémentations restent en `async fn`.
- État du routeur : `Arc<ListLaundries<C>>`, aucune borne `Clone` sur `C`.
- RM-11 tient par construction (ADR-002) : aucun test d'absence de route d'écriture.
- Double des tests unitaires écrit à la main : `FakeLaundryCatalog` rend les lessives qu'on lui donne, sans compteur ni espion.
- Tests de contrat sur le routeur réel avec base SQLite en mémoire migrée, appelé par `tower::ServiceExt::oneshot`, sans serveur réseau.

## Test policy and scopes <!-- kit:test-policy -->

**Politique** : cas d'usage = double alimenté puis résultat comparé ; jamais d'espion ni de compteur d'appels ; jamais de test direct de `Laundry` : il est prouvé par `ListLaundries`. Adaptateur = base en mémoire migrée, données insérées en SQL. Contrat = statut et corps JSON. Étiquette : `/// [RM catalog/RM-xx]` au-dessus de `#[tokio::test]`.

**IT regression scope** : `cargo test --test integration catalog::`. Racines : `tests/integration/catalog/`.

**Global green scope** : `cargo build --all-targets` ; `cargo test --test unit` ; `cargo test --test integration` ; `cargo test --test contract`.

**E2E** : omis — consultation sans cycle de vie.

## Code elements <!-- kit:code-elements -->

### Domain

**`catalog::Laundry`** (`src/domain/catalog/laundry.rs`) — _new_
- champs : `id: LaundryId`, `name: String`, `description: Option<String>` (scalaire facultatif, DDD-11), `recipes: Vec<RecipeSummary>` (vide = aucune recette).
- `restore(id, name, description, recipes) -> Laundry` (DDD-06, appelé par l'adaptateur).
- `visible(self) -> Option<Laundry>` : garde les recettes complètes ; `None` si aucune (RM-02, RM-04).

**`catalog::RecipeSummary`** — `id: RecipeId`, `label: String`, `ingredient_count: u32`, `step_count: u32` ; `is_complete(&self) -> bool` : au moins un ingrédient et une étape (RM-04).

**`catalog::LaundryId`, `catalog::RecipeId`** — `pub struct LaundryId(pub i64)`, `pub struct RecipeId(pub i64)`.

**`catalog::LaundryCatalog`** (`src/domain/catalog/laundry_catalog.rs`) — _new_, port
- `fn list_laundries(&self) -> impl Future<Output = Result<Vec<Laundry>, CatalogError>> + Send` : toutes les lessives et leurs recettes, par ordre de création.
- `enum CatalogError { Storage(String) }`.

### Application

**`catalog::ListLaundries<C: LaundryCatalog>`** (`src/application/catalog/list_laundries.rs`) — _new_
- `new(catalog: C)` ; `pub async fn execute(&self) -> Result<Vec<Laundry>, CatalogError>` : lit le port, garde `visible()`, ordre conservé.

### Adapters

**`adapters::sqlite::SqliteLaundryCatalog`** (`src/adapters/sqlite/sqlite_laundry_catalog.rs`) — _new_
- `new(pool: SqlitePool)` ; implémente `LaundryCatalog::list_laundries` : 2 requêtes, assemblage en mémoire, `Laundry::restore`.

**`adapters::http`** (`src/adapters/http/mod.rs`) — _new_ — `pub fn router<C: LaundryCatalog + Send + Sync + 'static>(catalog: C) -> Router` (état `Arc<ListLaundries<C>>`) ; route `GET /laundries` ; `impl IntoResponse for CatalogError` : seule correspondance erreur → statut (`Storage` → 500), étendue par F3.

**`adapters::http::laundries`** (`src/adapters/http/laundries.rs`) — _new_
- `GET /laundries` → `ListLaundries` → 200, corps `[{ "id", "name", "description" (null si absente), "recipes": [{ "id", "label" }] }]` ; erreur → `CatalogError` converti par `http/mod.rs`.

**Binaire** (`src/main.rs`) — _new_ — lit `DATABASE_URL` et `BIND_ADDR` (défaut `127.0.0.1:3000`), `sqlite::connect`, sert `http::router`.

## Cycles

```json
{
 "declaratives": [
  "Cargo.toml — dependencies: axum 0.8, serde 1 (feature derive), serde_json 1; dev-dependencies: tower 0.5 (feature util), http-body-util 0.1"
 ],
 "cycles": [
  {
   "id": "C1",
   "wave": 1,
   "behaviour": "Le catalogue rend les lessives visibles avec leurs seules recettes complètes",
   "rmcu": "RM-02, RM-04 / CU-03",
   "steps": [
    "1. Un visiteur obtient les lessives visibles et leurs recettes complètes"
   ],
   "level": "UT",
   "skill": "tests-unit",
   "testClass": "list_laundries",
   "fixture": "FakeLaundryCatalog",
   "methods": [
    "list_laundries.should_return_laundries_with_their_recipes_when_every_recipe_is_complete",
    "list_laundries.should_hide_laundry_when_it_has_no_complete_recipe",
    "list_laundries.should_hide_recipe_when_it_has_no_ingredient",
    "list_laundries.should_hide_recipe_when_it_has_no_step"
   ],
   "full": [
    "tests/unit/main.rs",
    "tests/unit/catalog/mod.rs (to create)",
    "tests/unit/catalog/list_laundries.rs (to create)",
    "tests/unit/catalog/fake_laundry_catalog.rs (to create)"
   ],
   "bounded": [],
   "observation": "lessives et recettes rendues par ListLaundries::execute, dans l'ordre donné par le double",
   "outOfScope": "ordre de création (C2), exposition HTTP (C3)",
   "toCreate": [
    "src/domain/catalog/mod.rs",
    "src/domain/catalog/laundry.rs",
    "src/domain/catalog/laundry_catalog.rs",
    "src/application/catalog/mod.rs",
    "src/application/catalog/list_laundries.rs",
    "src/application/catalog/CLAUDE.md"
   ],
   "production": [
    "src/domain/mod.rs",
    "src/domain/catalog/mod.rs",
    "src/domain/catalog/laundry.rs",
    "src/domain/catalog/laundry_catalog.rs",
    "src/application/mod.rs",
    "src/application/catalog/mod.rs",
    "src/application/catalog/list_laundries.rs",
    "src/application/catalog/CLAUDE.md"
   ],
   "ripple": [],
   "boundedGreen": []
  },
  {
   "id": "C2",
   "wave": 2,
   "behaviour": "La base rend les lessives et leurs recettes par ordre de création",
   "rmcu": "RM-10 / CU-03",
   "steps": [
    "2. Le catalogue est lu dans la base par ordre de création"
   ],
   "level": "IT",
   "skill": "tests-integration",
   "testClass": "sqlite_laundry_catalog",
   "fixture": "catalog::migrated_pool",
   "methods": [
    "sqlite_laundry_catalog.should_list_laundries_in_creation_order_when_several_are_published",
    "sqlite_laundry_catalog.should_list_recipes_in_creation_order_with_ingredient_and_step_counts_when_laundry_has_several",
    "sqlite_laundry_catalog.should_return_empty_list_when_nothing_is_published"
   ],
   "full": [
    "tests/integration/catalog/mod.rs (new, created by F1)",
    "tests/integration/catalog/sqlite_laundry_catalog.rs (to create)"
   ],
   "bounded": [
    "src/domain/catalog/laundry.rs (new, created by C1)",
    "src/domain/catalog/laundry_catalog.rs (new, created by C1)"
   ],
   "observation": "Vec<Laundry> rendu par SqliteLaundryCatalog::list_laundries après insertions SQL",
   "scenarios": "Lessives insérées 'B' puis 'A' : rendues 'B' puis 'A' (ordre de création, pas alphabétique). Une recette à 2 ingrédients et 3 étapes rend ingredient_count 2, step_count 3 ; une recette sans étape rend step_count 0.",
   "outOfScope": "exposition HTTP (C3)",
   "toCreate": [
    "src/adapters/sqlite/sqlite_laundry_catalog.rs"
   ],
   "production": [
    "src/adapters/sqlite/mod.rs (new, created by F1)",
    "src/adapters/sqlite/sqlite_laundry_catalog.rs"
   ],
   "ripple": [],
   "boundedGreen": [
    "src/domain/catalog/laundry.rs (new, created by C1)",
    "src/domain/catalog/laundry_catalog.rs (new, created by C1)"
   ]
  },
  {
   "id": "C3",
   "wave": 3,
   "behaviour": "Le catalogue visible est servi en HTTP à tout visiteur",
   "rmcu": "RM-02 / CU-03",
   "steps": [
    "3. Le catalogue est consultable en HTTP sans identification"
   ],
   "level": "contract",
   "skill": "tests-contract",
   "testClass": "laundries_endpoint",
   "fixture": "catalog::app",
   "methods": [
    "laundries_endpoint.should_return_200_with_visible_laundries_when_catalog_is_published",
    "laundries_endpoint.should_return_200_with_empty_array_when_nothing_is_published",
    "laundries_endpoint.should_return_500_when_catalog_storage_fails"
   ],
   "full": [
    "tests/contract/main.rs (to create)",
    "tests/contract/catalog/mod.rs (to create)",
    "tests/contract/catalog/laundries_endpoint.rs (to create)"
   ],
   "bounded": [
    "src/application/catalog/list_laundries.rs (new, created by C1)",
    "src/adapters/sqlite/sqlite_laundry_catalog.rs (new, created by C2)"
   ],
   "observation": "statut 200 et corps JSON exact de GET /laundries, sans en-tête d'identification",
   "scenarios": "Fixture catalog::app : routeur sur base en mémoire migrée, lessives insérées en SQL. Une lessive sans recette complète est absente du corps ; description absente sérialisée null. Échec de stockage : pool fermé (SqlitePool::close) avant la requête → 500.",
   "outOfScope": "GET /recipes/{id} (F3)",
   "toCreate": [
    "src/adapters/http/mod.rs",
    "src/adapters/http/laundries.rs",
    "src/main.rs"
   ],
   "production": [
    "src/adapters/mod.rs",
    "src/adapters/http/mod.rs",
    "src/adapters/http/laundries.rs",
    "src/main.rs"
   ],
   "ripple": [],
   "boundedGreen": [
    "src/application/catalog/list_laundries.rs (new, created by C1)"
   ]
  }
 ]
}
```

## Hypothèses <!-- kit:assumptions -->

| # | Assumption | To be validated by |
|---|------------|--------------------|
