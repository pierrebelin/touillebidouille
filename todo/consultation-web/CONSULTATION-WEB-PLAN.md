# CONSULTATION-WEB-PLAN — Consulter le catalogue dans un navigateur

> Plan dérivé de `todo/consultation-web/SPEC-consultation-web.md`.
> Fiches de lot : `CONSULTATION-WEB-PLAN-F1.md`, `CONSULTATION-WEB-PLAN-F2.md`, `CONSULTATION-WEB-PLAN-F3.md`.

## 0. Résumé <!-- kit:summary -->

**Progress**: `0 / 3` (`0 %`)

### Batch execution

| Batch | Intent | RM/CU | Depends on | Repo | Execution | Reason |
|-------|--------|-------|------------|------|-----------|--------|
| F1 | La base refuse un nom ou un libellé en doublon sans casse ni accents, et un texte fait uniquement de blancs Unicode | RM-01, RM-03, RM-04 | — | . | sequential | fondation : migration et connexion SQLite |
| F2 | Un visiteur consulte le catalogue dans une application web Leptos rendue par le serveur puis hydratée | RM-02, RM-04, RM-17, RM-18 / CU-05 | F1 | . | sequential | `Cargo.toml` partagé avec F1 ; crée l'application web que F3 étend |
| F3 | Un visiteur consulte une recette, précautions en tête, quantités écrites à la française | RM-09, RM-12, RM-15, RM-16, RM-19 / CU-06 | F2 | . | sequential | étend l'application, le routeur web et les fonctions serveur de F2 |

### Batch F1 — Règles de saisie durcies dans la base — ✅ DONE (2026-12-14)
- [ ] 1. Le catalogue refuse un nom de lessive en doublon sans casse, sans accents ni blancs superflus, ou fait uniquement de blancs
- [ ] 2. Le catalogue refuse un libellé de recette en doublon dans sa lessive, ou un libellé ou une étape faits uniquement de blancs

### Batch F2 — Page catalogue — ✅ DONE (2026-12-14)
- [ ] 1. Un visiteur voit dans son navigateur les lessives visibles et le libellé de leurs recettes
- [ ] 2. Un catalogue sans lessive visible affiche un message

### Batch F3 — Page recette — ✅ DONE (2026-12-14)
- [ ] 1. Les quantités, unités et rendements s'écrivent à la française
- [ ] 2. Un visiteur voit une recette dans son navigateur, précautions en tête
- [ ] 3. Une recette indisponible affiche un message et un retour au catalogue

## 1. Périmètre <!-- kit:scope -->

- **Spec** : `todo/consultation-web/SPEC-consultation-web.md`
- **Contexte** : catalog (catalogue de lessives)
- **Couches** : migrations SQL, adapters (sqlite, web Leptos, écriture française), binaire `src/main.rs`, `Cargo.toml` ; domain et application réutilisés sans changement.
- **Réutilisation** : `ListLaundries` et `GetRecipe` (`src/application/catalog/`) servent les deux pages telles quelles ; `Laundry::visible`, `Recipe::is_complete`, `Recipe::precautions` portent déjà RM-02, RM-04 à la lecture et RM-09 ; `SqliteLaundryCatalog` inchangé hormis `#[derive(Clone)]` (F2). L'API JSON (`/laundries`, `/recipes/{id}`) reste en place pour les autres clients (MCP à venir).
- **Hors périmètre** : saisie dans le navigateur, filtres et recherche, impression (spec §10).
- **Hypothèses** : réglées avec l'utilisateur le 2026-12-14 — collation Rust sur les index uniques (ADR-003) ; Leptos en rendu serveur + hydratation intégré au serveur axum existant (ADR-004). Questions Major de la spec prises comme hypothèses, `user decision to validate` : Q1 et Q2 sans objet une fois F1 livré (H1 de la spec : aucune donnée) ; Q3 description faite de blancs = absente ; Q4 quantité arrondie à 2 décimales ; Q5 singulier en dessous de 2 (« 1,5 litre ») ; Q6 nom et libellé affichés tels que saisis, blancs de bord retirés.
- **Prérequis outillage (utilisateur, avant F2)** : `rustup target add wasm32-unknown-unknown` et `cargo install cargo-leptos --locked` — la cible wasm est exigée par le global green de F2 et F3.
- **Non-applicable rules** <!-- kit:na-rules -->: DDD-02: N/A — aucune commande ne modifie l'état, les règles de saisie sont tenues par le schéma ; DDD-03: N/A — aucune mutation d'agrégat ; DDD-04: N/A — aucune donnée nouvelle portant sa règle côté domaine, la forme comparée vit dans la collation ; DDD-05: N/A — lecture seule ; DDD-06: N/A — aucune création ni lecture de persistance nouvelle ; DDD-07: N/A — aucune mutation persistée ; DDD-08: N/A — aucune commande d'écriture ; DDD-11: N/A — domain et application inchangés ; APP-01: N/A — aucun cas d'usage créé ni modifié ; APP-02: N/A — aucun contrat applicatif créé ni modifié ; APP-03: N/A — aucune persistance d'agrégat par dépôt

## 2. Traçabilité <!-- kit:traceability -->

<!-- kit:cols item,owner,batch -->
| RM/CU | Code owner(s) | Batch |
|-------|---------------|-------|
| RM-01 — nom unique par forme comparée, non blanc | collation `catalog_key` sur `laundries_name_normalized` + déclencheur de non-blanc | F1 |
| RM-03 — libellé unique par forme comparée dans sa lessive | collation `catalog_key` sur `recipes_label_normalized` | F1 |
| RM-04 — libellé ou étape faits de blancs = absents | déclencheurs de non-blanc (F1) ; `Laundry::visible`, `Recipe::is_complete` à la lecture (F2, F3) | F1, F2, F3 |
| RM-02 — lessive visible avec une recette complète | `Laundry::visible` via `ListLaundries` | F2 |
| RM-17 — lecture sur téléphone | coquille HTML (viewport) + feuille de style de l'application web | F2 |
| RM-18 — catalogue vide | `CatalogPage` | F2 |
| CU-05 — catalogue dans un navigateur | `list_catalog` (fonction serveur) → `ListLaundries` → `CatalogPage` sur `/` | F2 |
| RM-09 — précautions sans doublon | `Recipe::precautions` via `GetRecipe` | F3 |
| RM-12 — étapes dans l'ordre | `SqliteLaundryCatalog::find_recipe` ; `RecipePage` les numérote | F3 |
| RM-15 — précautions en tête, encadré absent si vide | `RecipePage` | F3 |
| RM-16 — écriture française | `french_writing` (adapters, partagé web et MCP à venir) | F3 |
| RM-19 — recette indisponible | `get_recipe_sheet` → `None` → `RecipePage` | F3 |
| CU-06 — recette dans un navigateur | `get_recipe_sheet` (fonction serveur) → `GetRecipe` → `RecipePage` sur `/recettes/{id}` | F3 |
| T1 — comparaison Unicode au-delà de SQLite | ADR-003 — collation Rust `catalog_key` | F1 |
| T2 — mode de rendu | ADR-004 — Leptos SSR + hydratation dans le serveur axum | F2 |
| T3 — deux codes pour la cuillère à soupe | décision de F3 : la page écrit depuis `DosageUnit`, l'API JSON ne change pas | F3 |

## 3. Conception DDD et architecture <!-- kit:ddd-design -->

| RM/CU | Owning aggregate | Invariant / code consequence | Consistency | Batch |
|-------|------------------|------------------------------|-------------|-------|
| RM-01, RM-03, RM-04 | schéma SQLite + collation (ADR-003) | doublon ou blanc impossible à stocker → aucune revalidation à la lecture ni dans les pages | transaction SQLite | F1 |
| RM-02, RM-04, RM-18 / CU-05 | `Laundry` (modèle de lecture) | filtre de visibilité inchangé ; la page ne refiltre pas | lecture seule | F2 |
| RM-09, RM-12, RM-15, RM-16, RM-19 / CU-06 | `Recipe` (modèle de lecture) | précautions et ordre déjà portés par le modèle ; la page ne fait qu'écrire | lecture seule | F3 |

## 4. Éléments transverses <!-- kit:cross-cutting -->

- **Routes** : JSON `GET /laundries`, `GET /recipes/{id}` inchangées ; pages `GET /`, `GET /recettes/{id}` ; fonctions serveur sous `/api/`, en GET uniquement (ADR-002 de CREATION-LESSIVE) ; ressources `/pkg/` produites par cargo-leptos.
- **Features Cargo** : `ssr` par défaut (serveur, tests), `hydrate` pour la cible wasm — ADR-004.
- **Migrations** : `migrations/0003_catalog_key.sql` (F1) ; 0001 et 0002 ne sont jamais modifiées.
