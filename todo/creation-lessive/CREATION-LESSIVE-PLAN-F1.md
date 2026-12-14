# CREATION-LESSIVE-PLAN-F1 — Schéma du catalogue et référentiel initial — ✅ DONE (2026-12-14)

> Lot F1 du plan `CREATION-LESSIVE-PLAN.md`. Spec : `todo/creation-lessive/SPEC-creation-lessive.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** le détail ; **Cycles** les tests, chemins et ordre des cycles TDD.

## Intention <!-- kit:intent -->

Une migration SQL écrite à la main qui publie une lessive ou une recette contraire aux règles de saisie échoue, et le référentiel initial d'ingrédients et de précautions est publié (CU-01, CU-02). **RM** : RM-01, RM-03, RM-04, RM-05, RM-06, RM-07, RM-08, RM-12, RM-13, RM-14 | **CU** : CU-01, CU-02

## Conception <!-- kit:design -->

| Point | Decision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | APP-04 |
| Owning aggregate | aucun agrégat Rust : le schéma SQLite porte les règles de saisie (ADR-001) ; `adapters::sqlite` ouvre la base et applique les migrations, sans règle métier |
| Invariants | RM-01, RM-03 à RM-08, RM-12, RM-13 tenus par contraintes ; conséquence : F2 et F3 ne revalident aucune longueur, unité, borne ni doublon. Invariant partiel : RM-02 (lessive sans recette) et RM-04 (recette sans ingrédient ou sans étape) ne s'expriment pas en contrainte — le schéma les accepte, F2 et F3 les masquent à la lecture |
| Consistency | chaque migration s'applique dans sa transaction : une violation l'annule entière (RM-14 par construction) |
| Events | N/A — aucune mutation par événement |
| Access cost | ouverture : 1 connexion + application des migrations en attente ; aucun accès dépendant d'une entrée |

## Décisions <!-- kit:decisions -->

### ADR-001 — Catalogue publié par migrations SQL dans SQLite, via sqlx
Choice : lessives, recettes et référentiel sont écrits par des migrations SQL (`migrations/`, appliquées par `sqlx::migrate!`) ; le schéma porte les règles de saisie de la spec par contraintes, index uniques et déclencheurs.
Why : un seul administrateur saisit à la main (décision utilisateur 2026-12-14) ; aucune écriture applicative à protéger.
Rejected : création par l'API (pas de besoin immédiat, rôle admin à brancher) ; stockage en mémoire (pas de persistance réelle) ; rusqlite (synchrone dans un serveur async).
Consequences : toute règle de saisie nouvelle s'exprime dans le schéma tant que l'écriture passe par migration ; le jour où une route écrit, les règles passent au domaine et le schéma reste un filet ; F2/F3 ne revalident pas ce que le schéma garantit.
Links : CU-01, CU-02, RM-01, RM-03 à RM-08, RM-11 à RM-14

### Comparaison insensible à la casse limitée à l'ASCII
Choice : nom (RM-01) et libellé (RM-03) comparés sur `lower(trim(...))` de SQLite.
Why : sans extension ICU, SQLite ne replie que l'ASCII ; suffisant pour un catalogue saisi par une personne.
Rejected : colonne de clé normalisée remplie à la main (erreur de saisie) ; extension ICU (déploiement).
Links : RM-01, RM-03, Q1 de la spec (accents, ouverte) — « LESSIVE ÉTÉ » et « lessive été » ne sont pas détectés comme doublons.

- Unités stockées en codes : dosage `g`, `kg`, `ml`, `l`, `tbsp` (cuillère à soupe), `tsp` (cuillère à café) ; rendement `litre`, `wash`.
- RM-13 « 128 ingrédients au plus » : contrainte d'ensemble, tenue par un déclencheur à l'insertion (H4 de la spec).
- Requêtes sqlx à l'exécution (`query`, `query_as`), jamais les macros vérifiées à la compilation : la compilation ne réclame pas de base.
- Tables `STRICT` : SQLite refuse une valeur du mauvais type (un texte `'deux'` en quantité passerait sinon toute contrainte `> 0`).
- « Blanc » = espaces seuls, comme la spec (RM-01, RM-04) : `trim()` ne retire que les espaces ; tabulation et saut de ligne ne sont pas traités comme blancs.
- Déclencheur RM-13 posé sur l'insertion et sur la mise à jour du rattachement à une recette.
- `build.rs` signale `cargo:rerun-if-changed=migrations` : une migration ajoutée seule est bien embarquée par `sqlx::migrate!`.
- Clés étrangères actives : `SqliteConnectOptions` les active par défaut, `connect` ne le désactive pas.
- Base en mémoire des tests : pool à une seule connexion, sinon chaque connexion voit une base vide.
- Jeu initial du référentiel (H1, user decision to validate) : contenu de `migrations/0002_ingredient_referential.sql` décrit sous Éléments de code.
- `Cargo.lock` : régénéré par l'ajout des dépendances sqlx dans `Cargo.toml` ; à isoler dans le commit du lot avec `Cargo.toml`.

## Test policy and scopes <!-- kit:test-policy -->

**Politique** : chaque test ouvre une base en mémoire migrée (`connect_in_memory`), insère en SQL brut et observe l'acceptation ou le refus de l'insertion. Le refus est observé comme une erreur de base de données, sans assertion sur le texte du message SQLite. Étiquette de règle : `/// [RM catalog/RM-xx]` au-dessus de `#[tokio::test]`.

**IT regression scope** : `cargo test --test integration catalog::`. Racines disponibles : `tests/integration/catalog/` (créée ici).

**Global green scope** : `cargo build --all-targets` ; `cargo test --test unit` ; `cargo test --test integration`.

**E2E** : omis — aucun cycle de vie, le lot publie un schéma.

## Code elements <!-- kit:code-elements -->

### Migrations

**`migrations/0001_catalog.sql`** — _new_
- `laundries` : identifiant croissant (ordre de création), nom non blanc ≤ 128 caractères, description facultative ≤ 2048 ; unicité sur nom réduit en minuscules et sans espaces de bord (RM-01, RM-13).
- `recipes` : identifiant croissant, lessive (clé étrangère), libellé non blanc ≤ 128, quantité de rendement > 0, unité `litre` ou `wash`, entière si `wash` ; unicité (lessive, libellé normalisé) (RM-03, RM-04, RM-08, RM-13).
- `ingredients` (identifiant, nom), `precautions` (identifiant, texte), `ingredient_precautions` (ingrédient, précaution).
- `recipe_ingredients` : recette, ingrédient (clé étrangère vers `ingredients`), quantité > 0, unité dans la liste des codes ; clé primaire (recette, ingrédient) ; déclencheurs (insertion, mise à jour de la recette) refusant le 129e ingrédient d'une recette (RM-05, RM-06, RM-07, RM-13).
- Toutes les tables sont `STRICT`.
- `recipe_steps` : recette, position ≥ 1, texte non blanc ≤ 2048 ; clé primaire (recette, position) (RM-04, RM-12, RM-13).

**`migrations/0002_ingredient_referential.sql`** — _new_
- Jeu initial (H1) : savon de Marseille, cristaux de soude, bicarbonate de soude, percarbonate de soude, acide citrique, vinaigre blanc, eau ; précautions « Porter des gants », « Éviter le contact avec les yeux », « Tenir hors de portée des enfants » ; cristaux de soude et percarbonate portent les trois, acide citrique les deux dernières.

### Adapters

**`adapters::sqlite`** (`src/adapters/sqlite/mod.rs`) — _new_
- `pub async fn connect(url: &str) -> Result<SqlitePool, sqlx::Error>` : ouvre le pool avec `create_if_missing(true)` (fichier absent au premier lancement), applique `sqlx::migrate!()`.
- `pub async fn connect_in_memory() -> Result<SqlitePool, sqlx::Error>` : `sqlite::memory:`, une connexion, migrations appliquées.

## Cycles

```json
{
 "declaratives": [
  "Cargo.toml — dependencies: sqlx 0.8 (features runtime-tokio, sqlite, migrate), tokio 1 (features rt-multi-thread, macros); [[test]] entries not needed (tests/<suite>/main.rs auto-discovered)",
  "build.rs — mirrors no file (first build script); prints cargo:rerun-if-changed=migrations"
 ],
 "cycles": [
  {
   "id": "C1",
   "wave": 1,
   "behaviour": "Le schéma accepte une lessive complète, refuse chaque violation des règles de saisie et publie le référentiel initial",
   "rmcu": "RM-01, RM-03, RM-04, RM-05, RM-06, RM-07, RM-08, RM-12, RM-13 / CU-01, CU-02",
   "steps": [
    "1. Le catalogue publié refuse une lessive ou une recette qui viole les règles de saisie",
    "2. Le référentiel initial d'ingrédients et de précautions est publié"
   ],
   "level": "IT",
   "skill": "tests-integration",
   "testClass": "publish_laundry",
   "fixture": "catalog::migrated_pool",
   "methods": [
    "publish_laundry.should_store_laundry_when_recipe_is_complete",
    "publish_laundry.should_refuse_laundry_when_name_differs_only_by_case_and_spaces",
    "publish_laundry.should_refuse_laundry_when_name_is_blank",
    "publish_laundry.should_refuse_laundry_when_name_exceeds_128_characters",
    "publish_laundry.should_refuse_laundry_when_description_exceeds_2048_characters",
    "publish_laundry.should_refuse_recipe_when_label_already_used_in_same_laundry",
    "publish_laundry.should_store_recipe_when_label_used_in_another_laundry",
    "publish_laundry.should_refuse_recipe_when_label_is_blank",
    "publish_laundry.should_refuse_recipe_when_label_exceeds_128_characters",
    "publish_laundry.should_refuse_recipe_when_yield_is_not_positive",
    "publish_laundry.should_refuse_recipe_when_wash_yield_is_not_whole",
    "publish_laundry.should_refuse_ingredient_when_absent_from_referential",
    "publish_laundry.should_refuse_ingredient_when_quantity_is_not_positive",
    "publish_laundry.should_refuse_ingredient_when_unit_is_unknown",
    "publish_laundry.should_refuse_ingredient_when_already_in_recipe",
    "publish_laundry.should_refuse_ingredient_when_recipe_already_has_128",
    "publish_laundry.should_refuse_ingredient_when_quantity_is_text",
    "publish_laundry.should_refuse_ingredient_move_when_target_recipe_already_has_128",
    "publish_laundry.should_refuse_step_when_text_is_blank",
    "publish_laundry.should_refuse_step_when_text_exceeds_2048_characters",
    "publish_laundry.should_refuse_step_when_position_already_used",
    "ingredient_referential.should_provide_seeded_ingredients_with_their_precautions_when_database_is_migrated",
    "ingredient_referential.should_create_and_migrate_file_database_when_it_does_not_exist"
   ],
   "full": [
    "tests/integration/main.rs (to create)",
    "tests/integration/catalog/mod.rs (to create)",
    "tests/integration/catalog/publish_laundry.rs (to create)",
    "tests/integration/catalog/ingredient_referential.rs (to create)"
   ],
   "bounded": [],
   "observation": "insertion SQL acceptée ou refusée par la base ; référentiel lu après migration",
   "scenarios": "Blanc = '   '. Bornes : 129 caractères pour nom et libellé, 2049 pour description et étape ; le 129e ingrédient d'une recette, les 128 premiers insérés depuis des ingrédients créés par le test. Rendement en lavages 40.5 refusé, 2.5 litres accepté. Référentiel : 'Cristaux de soude' porte 'Porter des gants', 'Éviter le contact avec les yeux', 'Tenir hors de portée des enfants' (oracle : lu dans la base, pas compté). Base fichier : chemin unique sous std::env::temp_dir(), absent avant l'appel ; connect crée le fichier et le référentiel y est lu. Quantité texte 'deux' refusée (STRICT). Déclencheur : déplacer un ingrédient vers une recette en ayant déjà 128 est refusé.",
   "outOfScope": "lecture du catalogue (F2)",
   "toCreate": [
    "migrations/0001_catalog.sql",
    "migrations/0002_ingredient_referential.sql",
    "src/adapters/sqlite/mod.rs"
   ],
   "production": [
    "migrations/0001_catalog.sql",
    "migrations/0002_ingredient_referential.sql",
    "src/adapters/mod.rs",
    "src/adapters/sqlite/mod.rs"
   ],
   "ripple": [],
   "boundedGreen": []
  }
 ]
}
```

## Hypothèses <!-- kit:assumptions -->

| # | Assumption | To be validated by |
|---|------------|--------------------|
| H1 | Contenu du jeu initial d'ingrédients et de précautions (`migrations/0002_ingredient_referential.sql`) | user decision to validate |
