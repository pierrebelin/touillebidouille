# CREATION-LESSIVE-PLAN-F3 — Consulter une recette — ✅ DONE (2026-12-14)

> Lot F3 du plan `CREATION-LESSIVE-PLAN.md`. Spec : `todo/creation-lessive/SPEC-creation-lessive.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** le détail ; **Cycles** les tests, chemins et ordre des cycles TDD.

## Intention <!-- kit:intent -->

Un visiteur, identifié ou non, ouvre une recette : lessive, libellé, rendement, ingrédients dosés, étapes dans l'ordre et précautions héritées sans doublon (CU-04). **RM** : RM-04, RM-09, RM-12 | **CU** : CU-04

## Conception <!-- kit:design -->

| Point | Decision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-06, DDD-09, DDD-10, DDD-11, APP-01, APP-02, APP-04, APP-05, PERF-01 |
| Owning aggregate | `Recipe` (modèle de lecture) possède le dédoublonnage des précautions et sa complétude ; `GetRecipe` lit puis applique |
| Invariants | RM-09 : précautions dédoublonnées par identifiant, ordre de première apparition → aucun tri ni dédoublonnage dans l'adaptateur ; RM-12 : l'adaptateur rend les étapes triées par position → le domaine ne trie pas ; RM-04 : recette incomplète traitée comme introuvable ; unités et bornes garanties par le schéma de F1 |
| Consistency | requête pure, aucune écriture |
| Events | N/A — lecture seule |
| Access cost | lecture bornée par le schéma (APP-05) : au plus 128 ingrédients par recette (RM-13, F1), sans pagination ; 3 lectures (recette et sa lessive ; ingrédients avec leurs précautions ; étapes), indépendantes du nombre d'ingrédients et d'étapes |

## Décisions <!-- kit:decisions -->

### Recette incomplète rendue comme introuvable
Choice : `GetRecipe` refuse par `CatalogError::RecipeNotFound` une recette sans ingrédient ou sans étape ; HTTP 404.
Why : RM-04 côté lecture, cohérent avec F2 qui ne liste pas cette recette.
Rejected : 200 avec recette partielle (contredit RM-04) ; code d'erreur distinct (révèle une recette non publiée).
Links : RM-04, CU-04

- Dédoublonnage RM-09 sur `PrecautionId` (Q8 de la spec, 2026-12-14) : deux précautions de même texte et d'identifiants différents restent deux.
- Port étendu : `find_recipe` rend `Option<Recipe>` — l'absence d'une recette cherchée est un résultat, pas une erreur de stockage.
- `RecipeNotFound` ajouté à `CatalogError` ; la route F2 n'est pas touchée (elle ne produit pas ce cas).
- Ordre des ingrédients : ordre de saisie (`ORDER BY rowid` de `recipe_ingredients`) ; précautions d'un ingrédient par identifiant croissant — l'ordre de première apparition de RM-09 et le JSON exact en dépendent.
- `yield.quantity` sérialisé entier quand l'unité est `wash`, décimal quand `litre` (RM-08).
- `/recipes/{id}` non numérique → 404, comme une recette introuvable (rejet de chemin d'axum remplacé).
- Correspondance erreur → statut unique dans `http/mod.rs` (F2) ; C1 y ajoute `RecipeNotFound` → 404 pour que le `match` compile.
- Codes d'unité exposés tels quels en JSON (`g`, `kg`, `ml`, `l`, `tbsp`, `tsp` ; `litre`, `wash`).

## Test policy and scopes <!-- kit:test-policy -->

**Politique** : identique à F2 — double alimenté puis résultat comparé, jamais de test direct de `Recipe` ; adaptateur sur base en mémoire migrée ; contrat = statut et corps JSON. Étiquette : `/// [RM catalog/RM-xx]` au-dessus de `#[tokio::test]`.

**IT regression scope** : `cargo test --test integration catalog::`. Racines : `tests/integration/catalog/`.

**Global green scope** : `cargo build --all-targets` ; `cargo test --test unit` ; `cargo test --test integration` ; `cargo test --test contract`.

**E2E** : omis — consultation sans cycle de vie.

## Code elements <!-- kit:code-elements -->

### Domain

**`catalog::Recipe`** (`src/domain/catalog/recipe.rs`) — _new_
- champs : `id: RecipeId`, `laundry_id: LaundryId`, `laundry_name: String`, `label: String`, `recipe_yield: RecipeYield`, `ingredients: Vec<RecipeIngredient>` (vide = aucun), `steps: Vec<String>` (ordre de position).
- `restore(...) -> Recipe` (DDD-06).
- `is_complete(&self) -> bool` : au moins un ingrédient et une étape (RM-04).
- `precautions(&self) -> Vec<Precaution>` : union des précautions des ingrédients, une fois par `PrecautionId`, ordre de première apparition (RM-09).

**`catalog::RecipeYield`** — `quantity: f64`, `unit: YieldUnit` ; `enum YieldUnit { Litre, Wash }`.

**`catalog::RecipeIngredient`** — `ingredient_id: i64`, `name: String`, `quantity: f64`, `unit: DosageUnit`, `precautions: Vec<Precaution>` ; `enum DosageUnit { Gram, Kilogram, Millilitre, Litre, Tablespoon, Teaspoon }`.

**`catalog::Precaution`** — `id: PrecautionId`, `text: String` ; `pub struct PrecautionId(pub i64)`.

**`catalog::LaundryCatalog`** — _modified_ : `fn find_recipe(&self, id: RecipeId) -> impl Future<Output = Result<Option<Recipe>, CatalogError>> + Send` ; `CatalogError::RecipeNotFound` ajouté.

### Application

**`catalog::GetRecipe<C: LaundryCatalog>`** (`src/application/catalog/get_recipe.rs`) — _new_
- `pub async fn execute(&self, id: RecipeId) -> Result<Recipe, CatalogError>` : lit le port ; absente ou `!is_complete()` → `RecipeNotFound`.

### Adapters

**`SqliteLaundryCatalog::find_recipe`** — _new_ : 3 requêtes, étapes `ORDER BY position`, codes d'unité convertis en énumérations, `Recipe::restore`.

**`adapters::http::recipes`** (`src/adapters/http/recipes.rs`) — _new_
- `GET /recipes/{id}` → `GetRecipe` → 200, corps `{ "id", "laundry": { "id", "name" }, "label", "yield": { "quantity", "unit" }, "ingredients": [{ "id", "name", "quantity", "unit" }], "steps": [texte], "precautions": [{ "id", "text" }] }` ; `RecipeNotFound` → 404 ; `Storage` → 500.

**`adapters::http`** — _modified_ : route `GET /recipes/{id}` ajoutée au routeur.

## Cycles

```json
{
 "declaratives": [],
 "cycles": [
  {
   "id": "C1",
   "wave": 1,
   "behaviour": "Une recette complète est rendue avec ses étapes ordonnées et ses précautions sans doublon",
   "rmcu": "RM-04, RM-09, RM-12 / CU-04",
   "steps": [
    "1. Un visiteur obtient une recette complète avec ses précautions sans doublon"
   ],
   "level": "UT",
   "skill": "tests-unit",
   "testClass": "get_recipe",
   "fixture": "FakeLaundryCatalog",
   "methods": [
    "get_recipe.should_return_recipe_with_ingredients_and_steps_when_recipe_is_complete",
    "get_recipe.should_list_each_precaution_once_when_ingredients_share_it",
    "get_recipe.should_keep_both_precautions_when_same_text_has_different_ids",
    "get_recipe.should_refuse_with_recipe_not_found_when_recipe_does_not_exist",
    "get_recipe.should_refuse_with_recipe_not_found_when_recipe_has_no_ingredient",
    "get_recipe.should_refuse_with_recipe_not_found_when_recipe_has_no_step"
   ],
   "full": [
    "tests/unit/catalog/mod.rs (new, created by F2)",
    "tests/unit/catalog/get_recipe.rs (to create)",
    "tests/unit/catalog/fake_laundry_catalog.rs (new, created by F2)"
   ],
   "bounded": [
    "src/domain/catalog/laundry_catalog.rs (new, created by F2)"
   ],
   "observation": "Recipe rendue par GetRecipe::execute (précautions via Recipe::precautions) ou CatalogError::RecipeNotFound",
   "scenarios": "Cristaux de soude (précautions 1 'Porter des gants', 2 'Éviter le contact avec les yeux') et percarbonate (1, 3) → précautions 1, 2, 3 dans cet ordre. Précautions 4 et 5 de même texte 'Porter des gants' → les deux rendues.",
   "outOfScope": "tri des étapes par position (C2), HTTP (C3)",
   "toCreate": [
    "src/domain/catalog/recipe.rs",
    "src/application/catalog/get_recipe.rs"
   ],
   "production": [
    "src/domain/catalog/mod.rs (new, created by F2)",
    "src/domain/catalog/recipe.rs",
    "src/domain/catalog/laundry_catalog.rs (new, created by F2)",
    "src/application/catalog/mod.rs (new, created by F2)",
    "src/application/catalog/get_recipe.rs",
    "src/application/catalog/CLAUDE.md (new, created by F2)"
   ],
   "ripple": [
    "src/adapters/sqlite/sqlite_laundry_catalog.rs (new, created by F2) — find_recipe ajouté au trait : implémentation à fournir pour compiler (corps réel en C2)",
    "src/adapters/http/mod.rs (new, created by F2) — bras CatalogError::RecipeNotFound → 404 ajouté à impl IntoResponse"
   ],
   "boundedGreen": []
  },
  {
   "id": "C2",
   "wave": 2,
   "behaviour": "La base rend une recette avec ses ingrédients, leurs précautions et ses étapes par position",
   "rmcu": "RM-12 / CU-04",
   "steps": [
    "2. La recette est lue dans la base avec ses étapes dans l'ordre"
   ],
   "level": "IT",
   "skill": "tests-integration",
   "testClass": "sqlite_recipe",
   "fixture": "catalog::migrated_pool",
   "methods": [
    "sqlite_recipe.should_find_recipe_with_ingredients_precautions_and_steps_when_recipe_exists",
    "sqlite_recipe.should_return_steps_in_position_order_when_inserted_out_of_order",
    "sqlite_recipe.should_return_ingredients_in_insertion_order_when_recipe_has_several",
    "sqlite_recipe.should_return_none_when_recipe_does_not_exist"
   ],
   "full": [
    "tests/integration/catalog/mod.rs (new, created by F2)",
    "tests/integration/catalog/sqlite_recipe.rs (to create)"
   ],
   "bounded": [
    "src/domain/catalog/recipe.rs (new, created by C1)",
    "src/domain/catalog/laundry_catalog.rs (new, created by F2)"
   ],
   "observation": "Option<Recipe> rendue par SqliteLaundryCatalog::find_recipe après insertions SQL",
   "scenarios": "Étapes insérées aux positions 3, 1, 2 → rendues 1, 2, 3. Ingrédients et précautions insérés par le test (pas le jeu initial H1 de F1) → précautions lues depuis la base, par identifiant croissant ; ingrédients rendus dans l'ordre d'insertion. Unité 'tbsp' → DosageUnit::Tablespoon ; 'wash' → YieldUnit::Wash.",
   "outOfScope": "HTTP (C3)",
   "toCreate": [],
   "production": [
    "src/adapters/sqlite/sqlite_laundry_catalog.rs (new, created by F2)"
   ],
   "ripple": [],
   "boundedGreen": [
    "src/domain/catalog/recipe.rs (new, created by C1)"
   ]
  },
  {
   "id": "C3",
   "wave": 3,
   "behaviour": "Une recette complète est servie en HTTP à tout visiteur, sinon 404",
   "rmcu": "RM-04, RM-09 / CU-04",
   "steps": [
    "3. La recette est consultable en HTTP sans identification"
   ],
   "level": "contract",
   "skill": "tests-contract",
   "testClass": "recipe_endpoint",
   "fixture": "catalog::app",
   "methods": [
    "recipe_endpoint.should_return_200_with_recipe_and_precautions_when_recipe_is_published",
    "recipe_endpoint.should_serialize_wash_yield_as_integer_when_unit_is_wash",
    "recipe_endpoint.should_return_404_when_recipe_does_not_exist",
    "recipe_endpoint.should_return_404_when_recipe_is_incomplete",
    "recipe_endpoint.should_return_404_when_recipe_id_is_not_a_number"
   ],
   "full": [
    "tests/contract/catalog/mod.rs (new, created by F2)",
    "tests/contract/catalog/recipe_endpoint.rs (to create)"
   ],
   "bounded": [
    "src/application/catalog/get_recipe.rs (new, created by C1)"
   ],
   "observation": "statut et corps JSON exact de GET /recipes/{id}, sans en-tête d'identification",
   "outOfScope": "aucune",
   "toCreate": [
    "src/adapters/http/recipes.rs"
   ],
   "production": [
    "src/adapters/http/mod.rs (new, created by F2)",
    "src/adapters/http/recipes.rs"
   ],
   "ripple": [],
   "boundedGreen": [
    "src/application/catalog/get_recipe.rs (new, created by C1)"
   ]
  }
 ]
}
```

## Hypothèses <!-- kit:assumptions -->

| # | Assumption | To be validated by |
|---|------------|--------------------|
