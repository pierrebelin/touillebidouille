# CREATION-LESSIVE-PLAN — Création d'une lessive

> Plan dérivé de `todo/creation-lessive/SPEC-creation-lessive.md`.
> Fiches de lot : `CREATION-LESSIVE-PLAN-F1.md`, `CREATION-LESSIVE-PLAN-F2.md`, `CREATION-LESSIVE-PLAN-F3.md`.

## 0. Résumé <!-- kit:summary -->

**Progress**: `0 / 3` (`0 %`)

### Batch execution

| Batch | Intent | RM/CU | Depends on | Repo | Execution | Reason |
|-------|--------|-------|------------|------|-----------|--------|
| F1 | La base SQLite du catalogue refuse toute lessive ou recette qui viole les règles de saisie, et publie le référentiel initial d'ingrédients | RM-01, RM-03 à RM-08, RM-12 à RM-14 / CU-01, CU-02 | — | . | sequential | fondation : schéma et migrations |
| F2 | Un visiteur consulte le catalogue des lessives visibles, par ordre de création, en HTTP | RM-02, RM-04, RM-10, RM-11 / CU-03 | F1 | . | sequential | lit le schéma de F1 ; crée le port, l'adaptateur SQLite et le routeur que F3 étend |
| F3 | Un visiteur consulte une recette avec ses précautions héritées, en HTTP | RM-04, RM-09, RM-12 / CU-04 | F2 | . | sequential | étend le port, l'adaptateur et le routeur de F2 |

### Batch F1 — Schéma du catalogue et référentiel initial — ✅ DONE (2026-12-14)
- [ ] 1. Le catalogue publié refuse une lessive ou une recette qui viole les règles de saisie
- [ ] 2. Le référentiel initial d'ingrédients et de précautions est publié

### Batch F2 — Consulter le catalogue des lessives — ✅ DONE (2026-12-14)
- [ ] 1. Un visiteur obtient les lessives visibles et leurs recettes complètes
- [ ] 2. Le catalogue est lu dans la base par ordre de création
- [ ] 3. Le catalogue est consultable en HTTP sans identification

### Batch F3 — Consulter une recette — ✅ DONE (2026-12-14)
- [ ] 1. Un visiteur obtient une recette complète avec ses précautions sans doublon
- [ ] 2. La recette est lue dans la base avec ses étapes dans l'ordre
- [ ] 3. La recette est consultable en HTTP sans identification

## 1. Périmètre <!-- kit:scope -->

- **Spec** : `todo/creation-lessive/SPEC-creation-lessive.md`
- **Contexte** : catalog (catalogue de lessives)
- **Couches** : migrations SQL, domain, application, adapters (sqlite, http), binaire `src/main.rs`
- **Réutilisation** : aucune — crate vide (`src/domain/mod.rs`, `src/application/mod.rs`, `src/adapters/mod.rs` vides, aucun test).
- **Hors périmètre** : création de lessive et de recette par l'API, contrôle du rôle administrateur — lessives et recettes sont publiées par des migrations SQL écrites à la main (décision utilisateur 2026-12-14, ADR-001) ; RM-11 tient par construction : aucune route n'écrit. Gestion du référentiel, modification, suppression : spec.
- **Hypothèses** : réglées le 2026-12-14 — stockage SQLite via sqlx, API HTTP axum en lecture seule, référentiel initial en migration. À valider (non bloquant) : contenu du jeu initial d'ingrédients (décisions de F1) ; Q1 de la spec (accents) — la comparaison insensible à la casse ne replie que l'ASCII (décision F1).
- **Non-applicable rules** <!-- kit:na-rules -->: DDD-02: N/A — aucune commande ne modifie l'état, publication par migration ; DDD-03: N/A — aucune mutation d'agrégat ; DDD-04: N/A — côté lecture, identifiants et textes ne portent aucune règle propre, les règles de saisie sont tenues par le schéma (ADR-001) ; DDD-05: N/A — lecture seule, aucun agrégat n'en référence un autre ; DDD-07: N/A — aucune mutation persistée par événement ; DDD-08: N/A — aucune commande d'écriture ; APP-03: N/A — aucune persistance d'agrégat par dépôt, écriture par migration

## 2. Traçabilité <!-- kit:traceability -->

<!-- kit:cols item,owner,batch -->
| RM/CU | Code owner(s) | Batch |
|-------|---------------|-------|
| CU-01, CU-02 — publier une lessive, ajouter une recette | migration SQL écrite à la main, refusée par le schéma de `migrations/` | F1 |
| RM-01 — nom de lessive unique et non vide | index unique sur le nom normalisé + contrainte de non-blanc | F1 |
| RM-02 — lessive née avec une recette | `Laundry::visible()` : une lessive sans recette complète n'est pas exposée | F2 |
| RM-03 — libellé unique dans la lessive | index unique (lessive, libellé normalisé) | F1 |
| RM-04 — recette complète | contraintes de non-blanc (F1) ; `RecipeSummary::is_complete()`, `Recipe::is_complete()` à la lecture | F1, F2, F3 |
| RM-05 — ingrédients du référentiel | clé étrangère vers le référentiel | F1 |
| RM-06 — dosage | contraintes quantité > 0 et unité dans la liste | F1 |
| RM-07 — ingrédient unique par recette | clé primaire (recette, ingrédient) | F1 |
| RM-08 — rendement | contraintes > 0, unité litre/lavage, lavages entiers | F1 |
| RM-09 — précautions héritées sans doublon | `Recipe::precautions()` | F3 |
| RM-10 — visibilité immédiate | lecture directe en base, sans cache : `SqliteLaundryCatalog` | F2 |
| RM-11 — catalogue réservé à l'administrateur | par construction : aucune route d'écriture (ADR-002) | F2 |
| RM-12 — ordre des étapes | clé (recette, position) (F1) ; lecture triée par position (F3) | F1, F3 |
| RM-13 — bornes de saisie | contraintes de longueur, déclencheur limitant à 128 ingrédients | F1 |
| RM-14 — premier motif | par construction : SQLite interrompt la migration à la première violation | F1 |
| CU-03 — consulter le catalogue | `ListLaundries::execute` → `SqliteLaundryCatalog::list_laundries` → `GET /laundries` | F2 |
| CU-04 — consulter une recette | `GetRecipe::execute` → `SqliteLaundryCatalog::find_recipe` → `GET /recipes/{id}` | F3 |

## 3. Conception DDD et architecture <!-- kit:ddd-design -->

| RM/CU | Owning aggregate | Invariant / code consequence | Consistency | Batch |
|-------|------------------|------------------------------|-------------|-------|
| RM-01, RM-03 à RM-08, RM-12, RM-13 | schéma SQLite (ADR-001) | une ligne invalide ne peut exister → la lecture ne revalide ni longueurs, ni unités, ni doublons | transaction de migration | F1 |
| RM-02, RM-04 / CU-03 | `Laundry` (modèle de lecture) | complétude non exprimable en contrainte → filtre unique dans le domaine | lecture seule | F2 |
| RM-09, RM-12 / CU-04 | `Recipe` (modèle de lecture) | étapes déjà ordonnées par l'adaptateur ; dédoublonnage par identifiant de précaution | lecture seule | F3 |

## 4. Éléments transverses <!-- kit:cross-cutting -->

- **Dépendances** : `Cargo.toml` — sqlx, tokio (F1) ; axum, serde, serde_json, tower, http-body-util (F2), en déclaratifs.
- **Routes** : `GET /laundries` (F2), `GET /recipes/{id}` (F3), dans `src/adapters/http/mod.rs`.
- **Bornes** (APP-05) : catalogue non paginé, exception décidée en F2.
- **Migrations** : `migrations/` — produit de ce plan (ADR-001) : le schéma (F1) et le référentiel initial (F1) ; les lessives réelles sont ajoutées à la main ensuite.
