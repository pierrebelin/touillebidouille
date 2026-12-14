# CONSULTATION-WEB-PLAN-F3 — Page recette — ✅ DONE (2026-12-14)

> Lot F3 du plan `CONSULTATION-WEB-PLAN.md`. Spec : `todo/consultation-web/SPEC-consultation-web.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** le détail ; **Cycles** les tests, chemins et ordre des cycles TDD.

## Intention <!-- kit:intent -->

Un visiteur ouvre `/recettes/{id}` et voit la lessive, le libellé, l'encadré de sécurité en tête, le rendement, les ingrédients dosés écrits à la française et les étapes numérotées ; une recette inexistante ou incomplète affiche un message et un retour au catalogue (CU-06). **RM** : RM-04, RM-09, RM-12, RM-15, RM-16, RM-19 | **CU** : CU-06

## Conception <!-- kit:design -->

| Point | Decision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | DDD-01, DDD-09, DDD-10, APP-04, APP-05, PERF-01 |
| Owning aggregate | `Recipe` (modèle de lecture) via `GetRecipe`, inchangés ; `adapters::french_writing` écrit quantités, unités et rendements ; `adapters::web` traduit en vue et en HTML |
| Invariants | RM-04 (`Recipe::is_complete` dans `GetRecipe`), RM-09 (`Recipe::precautions`), RM-12 (ordre de l'adaptateur SQLite) déjà tenus ; conséquence : la page ne trie, ne filtre ni ne dédoublonne rien |
| Consistency | lecture seule, sans cache |
| Events | N/A — lecture seule |
| Access cost | 1 appel `find_recipe` par rendu (même coût que `GET /recipes/{id}`) ; APP-05 : lecture bornée par RM-13 (128 ingrédients), aucune pagination |

## Décisions <!-- kit:decisions -->

### Écriture française dans un module d'adaptateur partagé
Choice : `src/adapters/french_writing.rs` porte RM-16 en fonctions pures sur `DosageUnit` et `RecipeYield` ; compilé pour `ssr` et `hydrate`, il servira aussi l'adaptateur MCP à venir.
Why : RM-16 est une règle d'écriture du français, pas un invariant du catalogue ; le domaine reste neutre de langue ; un seul endroit pour la page et le MCP.
Rejected : méthodes `to_french` sur les types du domaine (langue dans le domaine) ; mise en forme dans les composants Leptos (non réutilisable par le MCP).
Links : RM-16

### Unité de la cuillère à soupe (T3)
Choice : la page écrit depuis `DosageUnit` (« c. à soupe ») ; l'API JSON garde `tbsp` et la base `cuillere_a_soupe`.
Why : chaque adaptateur traduit le même type du domaine ; changer le code JSON casserait les clients sans gain.
Rejected : aligner les codes JSON et SQL (rupture de contrat sans besoin).
Links : T3, RM-16

- `get_recipe_sheet` rend `Ok(None)` sur `CatalogError::RecipeNotFound` (inexistante ou incomplète, RM-19) ; un identifiant non numérique rend aussi le message d'indisponibilité ; la page indisponible répond 404 (`ResponseOptions`), comme `GET /recipes/{id}` ; `CatalogError::Storage` → erreur serveur, sans texte propre (aucun message hors spec) (revue 2026-12-14).
- Quantité arrondie à 2 décimales (Q4), singulier en dessous de 2 (Q5) : `user decision to validate`. L'accord se fait sur la valeur écrite (1.999 litre → « 2 litres ») ; une quantité positive qui s'arrondirait à 0 s'écrit « 0,01 » (revue 2026-12-14).
- Le contexte Leptos reçoit en plus `Arc<GetRecipe<SqliteLaundryCatalog>>` (décision de F2).

## Test policy and scopes <!-- kit:test-policy -->

**Politique** : unité = fonctions pures de `french_writing`, valeur d'entrée → texte attendu ; contrat = routeur de production (`web_app(pool)`) sur base en mémoire migrée, statut et texte du HTML. Étiquette : `/// [RM catalog/RM-xx]` au-dessus de `#[test]` ou `#[tokio::test]`.

**IT regression scope** : `cargo test --test integration catalog::` (aucun changement attendu). Racines : `tests/integration/catalog/`.

**Global green scope** : `cargo build --all-targets` ; `cargo test --test unit` ; `cargo test --test integration` ; `cargo test --test contract` ; `cargo build --lib --target wasm32-unknown-unknown --no-default-features --features hydrate`.

**E2E** : omis — consultation sans cycle de vie.

## Éléments de code <!-- kit:code-elements -->

### Adapters

**`french_writing`** — _new_, `src/adapters/french_writing.rs`
- `write_quantity(quantity: f64) -> String` : arrondi à 2 décimales, plancher 0,01 pour une quantité positive, zéros finaux retirés, virgule décimale.
- `write_dosage_unit(unit: DosageUnit) -> &'static str` : `g`, `kg`, `ml`, `l`, `c. à soupe`, `c. à café`.
- `write_dosage(quantity: f64, unit: DosageUnit) -> String` : « 1,5 l », « 1 c. à soupe ».
- `write_yield(recipe_yield: &RecipeYield) -> String` : « 1,5 litre », « 2 litres », « 1 lavage », « 20 lavages » — singulier quand la valeur écrite est sous 2.

**`adapters::web::recipe`** — _new_, `src/adapters/web/recipe.rs`
- `RecipeSheet { laundry_name, label, yield_text: String, precautions: Vec<String>, ingredients: Vec<IngredientLine>, steps: Vec<String> }`, `IngredientLine { name, dosage: String }` — `Serialize`, `Deserialize`, `Clone` ; `From<Recipe>` sous `ssr`, via `french_writing` et `Recipe::precautions`.
- `#[server(input = GetUrl)] get_recipe_sheet(id: i64) -> Result<Option<RecipeSheet>, ServerFnError>`.
- `#[component] RecipePage()` : paramètre `id` ; indisponible → message + lien `/` ; sinon lessive, libellé, encadré de sécurité si précautions, rendement, ingrédients, étapes en liste ordonnée, lien `/`.

**`adapters::web`** — _modified_ : route `/recettes/:id` → `RecipePage` ; contexte `Arc<GetRecipe<SqliteLaundryCatalog>>`.

**`adapters/mod.rs`** — _modified_ : `pub mod french_writing`.

## Cycles

```json
{
 "declaratives": [],
 "cycles": [
  {
   "id": "C1",
   "wave": 1,
   "behaviour": "Les quantités, unités de dosage et rendements s'écrivent à la française",
   "rmcu": "RM-16 / CU-06",
   "steps": [
    "1. Les quantités, unités et rendements s'écrivent à la française"
   ],
   "level": "UT",
   "skill": "tests-unit",
   "testClass": "french_writing",
   "fixture": "aucune — fonctions pures",
   "methods": [
    "french_writing.should_drop_decimals_when_quantity_is_whole",
    "french_writing.should_use_decimal_comma_when_quantity_is_fractional",
    "french_writing.should_round_to_two_decimals_when_quantity_has_more",
    "french_writing.should_abbreviate_spoons_when_unit_is_a_spoon",
    "french_writing.should_write_singular_yield_when_quantity_is_below_two",
    "french_writing.should_write_plural_yield_when_quantity_is_two_or_more",
    "french_writing.should_write_smallest_quantity_when_positive_quantity_rounds_to_zero",
    "french_writing.should_agree_yield_with_written_value_when_rounding_reaches_two"
   ],
   "full": [
    "tests/unit/catalog/french_writing.rs (to create)",
    "tests/unit/catalog/mod.rs"
   ],
   "bounded": [],
   "observation": "texte rendu par write_quantity, write_dosage, write_yield",
   "scenarios": "2.0 → « 2 » ; 1.5 → « 1,5 » ; 0.3333 → « 0,33 » ; 1.0 Tablespoon → « 1 c. à soupe », 2.0 Teaspoon → « 2 c. à café » ; 1.0 Wash → « 1 lavage », 1.5 Litre → « 1,5 litre » ; 2.0 Litre → « 2 litres », 20.0 Wash → « 20 lavages ». 0.004 → « 0,01 » ; 1.999 Litre → « 2 litres ».",
   "outOfScope": "page HTML (C2, C3)",
   "toCreate": [
    "src/adapters/french_writing.rs"
   ],
   "production": [
    "src/adapters/mod.rs",
    "src/adapters/french_writing.rs"
   ],
   "ripple": [],
   "boundedGreen": [],
   "models": [
    "tests/unit/catalog/get_recipe.rs — forme d'un test unitaire de la suite"
   ]
  },
  {
   "id": "C2",
   "wave": 2,
   "behaviour": "Une recette s'affiche en HTML, encadré de sécurité en tête, dosages à la française et étapes dans l'ordre",
   "rmcu": "RM-09, RM-12, RM-15, RM-16 / CU-06",
   "steps": [
    "2. Un visiteur voit une recette dans son navigateur, précautions en tête"
   ],
   "level": "contract",
   "skill": "tests-contract",
   "testClass": "recipe_page",
   "fixture": "catalog::web_app",
   "methods": [
    "recipe_page.should_show_recipe_with_yield_dosages_and_ordered_steps_when_recipe_is_published",
    "recipe_page.should_show_precautions_before_ingredients_when_recipe_has_precautions",
    "recipe_page.should_show_shared_precaution_once_when_ingredients_share_it",
    "recipe_page.should_omit_safety_box_when_recipe_has_no_precaution",
    "recipe_page.should_link_back_to_catalog_when_recipe_is_shown"
   ],
   "full": [
    "tests/contract/catalog/recipe_page.rs (to create)",
    "tests/contract/catalog/mod.rs"
   ],
   "bounded": [],
   "observation": "GET /recettes/{id} → 200, texte et ordre des fragments du HTML",
   "scenarios": "Oracle des précautions : lues dans le référentiel migré (Cristaux de soude, Percarbonate de soude), jamais comptées à la main. Recette : Cristaux de soude 1 cuillere_a_soupe, Percarbonate 1.5 kg, rendement 2 litre, étapes positions 2 « Verser » puis 1 « Mélanger » → « 2 litres », « 1 c. à soupe », « 1,5 kg », « Mélanger » avant « Verser ». Précaution avant « 2 litres » et avant le premier nom d'ingrédient dans le HTML. « Porter des gants » une seule fois. Bicarbonate seul → pas d'encadré de sécurité. Lien href=\"/\".",
   "outOfScope": "recette indisponible (C3)",
   "toCreate": [
    "src/adapters/web/recipe.rs"
   ],
   "production": [
    "src/adapters/web/mod.rs (new, created by F2)",
    "src/adapters/web/recipe.rs",
    "style/main.css (new, created by F2)"
   ],
   "ripple": [],
   "boundedGreen": [],
   "models": [
    "src/adapters/http/recipes.rs — vue RecipeBody construite depuis Recipe",
    "tests/contract/catalog/recipe_endpoint.rs — forme d'un test de contrat sur une recette"
   ]
  },
  {
   "id": "C3",
   "wave": 3,
   "behaviour": "Une recette inexistante, incomplète ou mal désignée affiche un message d'indisponibilité et un lien vers le catalogue",
   "rmcu": "RM-04, RM-19 / CU-06",
   "steps": [
    "3. Une recette indisponible affiche un message et un retour au catalogue"
   ],
   "level": "contract",
   "skill": "tests-contract",
   "testClass": "recipe_page",
   "fixture": "catalog::web_app",
   "methods": [
    "recipe_page.should_show_unavailable_message_with_catalog_link_when_recipe_does_not_exist",
    "recipe_page.should_show_unavailable_message_when_recipe_has_no_step",
    "recipe_page.should_show_unavailable_message_when_recipe_id_is_not_a_number"
   ],
   "full": [
    "tests/contract/catalog/recipe_page.rs (new, created by C2)"
   ],
   "bounded": [],
   "observation": "GET /recettes/{id} → 404, texte « Cette recette n'existe pas ou n'est plus disponible » et lien href=\"/\"",
   "scenarios": "Identifiant 9999 absent ; recette avec ingrédient sans étape ; /recettes/abc.",
   "outOfScope": "—",
   "toCreate": [],
   "production": [
    "src/adapters/web/recipe.rs (new, created by C2)"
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
