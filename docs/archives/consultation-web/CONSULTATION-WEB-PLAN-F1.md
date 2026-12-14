# CONSULTATION-WEB-PLAN-F1 — Règles de saisie durcies dans la base — ✅ DONE (2026-12-14)

> Lot F1 du plan `CONSULTATION-WEB-PLAN.md`. Spec : `todo/consultation-web/SPEC-consultation-web.md`.
> Lecture : **Intention**, **Conception**, **Décisions** disent pourquoi ; **Éléments de code** le détail ; **Cycles** les tests, chemins et ordre des cycles TDD.

## Intention <!-- kit:intent -->

Toute écriture dans le catalogue, quelle que soit sa voie, est refusée quand un nom ou un libellé double un autre sans casse, sans accents et blancs réduits, ou quand un nom, un libellé ou une étape n'est fait que de blancs Unicode (spec §8). **RM** : RM-01, RM-03, RM-04 | **CU** : —

## Conception <!-- kit:design -->

| Point | Decision |
|-------|----------|
| Applied rules <!-- kit:applied-rules --> | APP-04, DDD-09, DDD-10, PERF-01 |
| Owning aggregate | aucun agrégat Rust : le schéma SQLite porte les règles de saisie (ADR-001 de CREATION-LESSIVE) ; la forme comparée est la collation `catalog_key`, enregistrée par `adapters::sqlite` sur chaque connexion (ADR-003) |
| Invariants | RM-01, RM-03 : deux noms (libellés dans une même lessive) égaux selon `catalog_key` ne coexistent pas ; RM-04 : nom, libellé, étape égaux à `''` selon `catalog_key` sont refusés ; conséquence : F2 et F3 ne revalident ni doublon ni blanc |
| Consistency | une insertion ou mise à jour refusée l'est dans sa transaction ; une migration fautive est annulée entière |
| Events | N/A — aucune mutation par événement |
| Access cost | comparaison de collation O(longueur) par entrée d'index visitée ; aucun accès dépendant d'une entrée côté application |

## Décisions <!-- kit:decisions -->

### ADR-003 — Forme comparée tenue par une collation Rust dans SQLite
Choice : une collation `catalog_key`, écrite en Rust et enregistrée par `SqliteConnectOptions::collation` sur toute connexion ouverte par `adapters::sqlite`, compare les formes comparées (minuscules Unicode, décomposition NFKD et marques combinantes retirées, ligatures œ/æ/ß dépliées, blancs de bord retirés, blancs intérieurs réduits à un) ; les index uniques de nom et de libellé et les déclencheurs de non-blanc l'utilisent.
Why : la spec exige le refus quelle que soit la voie d'écriture (décision utilisateur 2026-12-14) ; SQLite ne replie que l'ASCII ; toute la Unicode est couverte.
Rejected : colonne générée par `replace()` en chaîne (liste fixe de lettres latines) ; colonne de clé remplie par l'application (contournable par une écriture SQL) ; extension ICU (déploiement, pas d'accents retirés).
Consequences : toute connexion au catalogue passe par `adapters::sqlite::connect` ou `connect_in_memory` ; une écriture par un outil SQLite externe échoue sur « no such collation sequence » — correction de données = migration de l'application ; toute nouvelle règle d'unicité textuelle réutilise `catalog_key` ; tout changement du résultat de `catalog_key`, montée de version de `unicode-normalization` comprise, part avec une migration `REINDEX catalog_key` (une collation modifiée sous un index unique le corrompt).
Links : T1, RM-01, RM-03, RM-04, D-04 de la spec

### Non-blanc par déclencheur plutôt que par CHECK
Choice : déclencheurs `BEFORE INSERT` et `BEFORE UPDATE` sur `laundries.name`, `recipes.label`, `recipe_steps.text`, qui lèvent `RAISE(ABORT, …)` quand la valeur vaut `''` selon `catalog_key` ; les CHECK de 0001 restent.
Why : modifier un CHECK impose de reconstruire la table sous SQLite ; le déclencheur suit le style des déclencheurs de 0001.
Rejected : reconstruction des trois tables (migration lourde, clés étrangères à réécrire).
Links : RM-01, RM-04

- La clé tient dans `src/adapters/sqlite/catalog_key.rs` : `pub fn catalog_key(text: &str) -> String` et `pub fn compare(a: &str, b: &str) -> Ordering` (ordre des clés). Dépendance `unicode-normalization` (NFKD puis retrait des marques combinantes).
- Blanc = `char::is_whitespace` (propriété Unicode White_Space : tabulation, retours, espace insécable, espaces fines…) plus les caractères de largeur nulle U+200B, U+200C, U+200D, U+2060, U+FEFF, U+180E (revue 2026-12-14).
- Ordre : minuscules, puis NFKD (replie aussi « ﬁ » → « fi »), puis retrait des marques combinantes, puis œ → oe, æ → ae, ß → ss (« Œ », « Æ », « ẞ » sont déjà en minuscules à cette étape — H2 de la spec), puis blancs (revue 2026-12-14).
- 0001 et 0002 ne sont pas modifiées : `migrations/0003_catalog_key.sql` supprime puis recrée `laundries_name_normalized` et `recipes_label_normalized` avec `COLLATE catalog_key`.
- Le test existant `should_refuse_laundry_when_name_differs_only_by_case_and_spaces` reste vert sans changement.
- `Cargo.lock` : fichier modifié par l'ajout de la dépendance `unicode-normalization` dans `Cargo.toml` ; à isoler au commit du lot.

## Test policy and scopes <!-- kit:test-policy -->

**Politique** : identique à F1 de CREATION-LESSIVE — insertions SQL brutes sur une base en mémoire migrée (`migrated_pool`), refus ou acceptation observés sur le résultat de l'insertion. Étiquette : `/// [RM catalog/RM-xx]` au-dessus de `#[tokio::test]`.

**IT regression scope** : `cargo test --test integration catalog::`. Racines : `tests/integration/catalog/`.

**Global green scope** : `cargo build --all-targets` ; `cargo test --test unit` ; `cargo test --test integration` ; `cargo test --test contract`.

**E2E** : omis — aucun cycle de vie.

## Éléments de code <!-- kit:code-elements -->

### Adapters

**`catalog_key`** — _new_, `src/adapters/sqlite/catalog_key.rs`
- `catalog_key(text: &str) -> String` : minuscules, NFKD, marques combinantes retirées, ligatures dépliées, puis blancs (et largeur nulle) de bord retirés et suites intérieures réduites à une espace.
- `compare(a: &str, b: &str) -> Ordering` : `catalog_key(a).cmp(&catalog_key(b))`.

**`connect`, `connect_in_memory`** — _modified_, `src/adapters/sqlite/mod.rs`
- Options de connexion : `.collation("catalog_key", compare)` avant `migrate` ; `connect_in_memory` passe à `SqliteConnectOptions` pour porter la collation.

**`0003_catalog_key.sql`** — _new_
- `DROP INDEX` puis `CREATE UNIQUE INDEX laundries_name_normalized ON laundries (name COLLATE catalog_key)` et `recipes_label_normalized ON recipes (laundry_id, label COLLATE catalog_key)`.
- Déclencheurs `laundries_name_not_blank_on_insert|update`, `recipes_label_not_blank_on_insert|update`, `recipe_steps_text_not_blank_on_insert|update` : `WHEN NEW.x = '' COLLATE catalog_key` → `RAISE(ABORT, '<champ> is blank')`.

## Cycles

```json
{
 "declaratives": [],
 "cycles": [
  {
   "id": "C1",
   "wave": 1,
   "behaviour": "Un nom de lessive en doublon par forme comparée, ou fait uniquement de blancs Unicode, est refusé",
   "rmcu": "RM-01, RM-04",
   "steps": [
    "1. Le catalogue refuse un nom de lessive en doublon sans casse, sans accents ni blancs superflus, ou fait uniquement de blancs"
   ],
   "level": "IT",
   "skill": "tests-integration",
   "testClass": "publish_laundry",
   "fixture": "catalog::migrated_pool",
   "methods": [
    "publish_laundry.should_refuse_laundry_when_name_differs_only_by_accented_capital",
    "publish_laundry.should_refuse_laundry_when_name_differs_only_by_accents",
    "publish_laundry.should_refuse_laundry_when_name_differs_only_by_ligature",
    "publish_laundry.should_refuse_laundry_when_name_differs_only_by_inner_spaces",
    "publish_laundry.should_refuse_laundry_when_name_differs_only_by_edge_tab",
    "publish_laundry.should_refuse_laundry_when_name_is_only_unicode_whitespace",
    "publish_laundry.should_refuse_laundry_when_name_is_only_zero_width_characters",
    "publish_laundry.should_refuse_laundry_rename_when_new_name_is_taken"
   ],
   "full": [
    "tests/integration/catalog/publish_laundry.rs"
   ],
   "bounded": [
    "tests/integration/catalog/mod.rs"
   ],
   "observation": "insert_laundry renvoie Ok ou Err ; UPDATE du nom renvoie Err",
   "scenarios": "Existant « Lessive Écologique » : refusés « lessive écologique », « LESSIVE ECOLOGIQUE », « Lessive  écologique » (deux espaces), « Lessive écologique\\t » . Ligature : « Lessive Œuf » puis « lessive oeuf » refusé. Blancs seuls : « \\t », « \\u{00A0}\\u{2009} ». Largeur nulle seule : « \\u{200B}\\u{FEFF} ». Majuscule ligaturée : « LESSIVE ŒUF » face à « lessive oeuf ». Renommage : UPDATE d'une autre lessive vers « lessive ecologique » refusé (accent seul : vert impossible avec lower()).",
   "outOfScope": "libellés et étapes (C2)",
   "toCreate": [
    "migrations/0003_catalog_key.sql",
    "src/adapters/sqlite/catalog_key.rs"
   ],
   "production": [
    "Cargo.toml",
    "migrations/0003_catalog_key.sql",
    "src/adapters/sqlite/mod.rs",
    "src/adapters/sqlite/catalog_key.rs"
   ],
   "ripple": [],
   "boundedGreen": [],
   "models": [
    "migrations/0001_catalog.sql — style des index et déclencheurs"
   ]
  },
  {
   "id": "C2",
   "wave": 2,
   "behaviour": "Un libellé de recette en doublon dans sa lessive par forme comparée, ou un libellé ou une étape faits uniquement de blancs Unicode, sont refusés",
   "rmcu": "RM-03, RM-04",
   "steps": [
    "2. Le catalogue refuse un libellé de recette en doublon dans sa lessive, ou un libellé ou une étape faits uniquement de blancs"
   ],
   "level": "IT",
   "skill": "tests-integration",
   "testClass": "publish_laundry",
   "fixture": "catalog::migrated_pool",
   "methods": [
    "publish_laundry.should_refuse_recipe_when_label_differs_only_by_accented_capital",
    "publish_laundry.should_refuse_recipe_when_label_differs_only_by_accents",
    "publish_laundry.should_refuse_recipe_when_label_is_only_unicode_whitespace",
    "publish_laundry.should_refuse_step_when_text_is_only_a_tab",
    "publish_laundry.should_refuse_step_when_text_is_only_non_breaking_spaces",
    "publish_laundry.should_refuse_step_update_when_new_text_is_blank"
   ],
   "full": [
    "tests/integration/catalog/publish_laundry.rs"
   ],
   "bounded": [
    "tests/integration/catalog/mod.rs"
   ],
   "observation": "insert_recipe, insert_step renvoient Ok ou Err ; UPDATE du texte d'étape renvoie Err",
   "scenarios": "Existant « À froid » dans la lessive : « à froid » et « A froid » refusés. Étapes : « \\t », « \\u{00A0}\\u{00A0} » refusées ; UPDATE d'une étape « Mélanger » vers « \\n » refusé.",
   "outOfScope": "lecture du catalogue (F2, F3)",
   "toCreate": [],
   "production": [
    "migrations/0003_catalog_key.sql"
   ],
   "ripple": [],
   "boundedGreen": []
  },
  {
   "id": "C3",
   "wave": 3,
   "guard": true,
   "behaviour": "Des noms ou libellés réellement différents restent acceptés, et un même libellé reste permis dans deux lessives",
   "rmcu": "RM-01, RM-03",
   "steps": [
    "1. Le catalogue refuse un nom de lessive en doublon sans casse, sans accents ni blancs superflus, ou fait uniquement de blancs",
    "2. Le catalogue refuse un libellé de recette en doublon dans sa lessive, ou un libellé ou une étape faits uniquement de blancs"
   ],
   "level": "IT",
   "skill": "tests-integration",
   "testClass": "publish_laundry",
   "fixture": "catalog::migrated_pool",
   "methods": [
    "publish_laundry.should_store_laundry_when_name_differs_by_a_letter",
    "publish_laundry.should_store_recipe_when_accent_insensitive_label_is_used_in_another_laundry"
   ],
   "full": [
    "tests/integration/catalog/publish_laundry.rs"
   ],
   "bounded": [
    "tests/integration/catalog/mod.rs"
   ],
   "observation": "insert_laundry, insert_recipe renvoient Ok, avant et après C1/C2",
   "scenarios": "« Lessive Écologique » puis « Lessive économique » acceptée. « À froid » dans une lessive, « a froid » dans une autre acceptée.",
   "outOfScope": "refus (C1, C2)",
   "toCreate": [],
   "production": [],
   "ripple": [],
   "boundedGreen": []
  }
 ]
}
```

## Hypothèses <!-- kit:assumptions -->

| # | Hypothèse | À valider par |
|---|------------|--------------------|
