# CREATION-LESSIVE — Création d'une lessive

> Un administrateur alimente le catalogue de lessives maison : il crée une lessive avec sa première recette, puis lui ajoute d'autres recettes (variantes). Les utilisateurs consultent ce catalogue pour fabriquer leur lessive, avec les précautions de sécurité des ingrédients utilisés.

## 1. Contexte <!-- kit:context -->
Les utilisateurs veulent fabriquer leur lessive eux-mêmes à partir de recettes fiables. Sans catalogue édité, pas de source de recettes cohérente ni de précautions de sécurité sur les ingrédients irritants (cristaux de soude, percarbonate).

## 2. Vocabulaire <!-- kit:vocabulary -->
| Terme | Définition |
|---|---|
| Lessive | Produit nommé du catalogue (ex. « Lessive liquide au savon de Marseille ») qui regroupe une ou plusieurs recettes. |
| Recette | Variante de fabrication d'une lessive : libellé, ingrédients dosés, étapes, rendement. |
| Référentiel d'ingrédients | Liste des ingrédients connus, avec leurs précautions de sécurité ; géré hors de cette spec. |
| Rendement | Quantité de lessive obtenue par une recette (ex. 2 litres, 40 lavages). |
| Précaution | Consigne de sécurité attachée à un ingrédient du référentiel (ex. « porter des gants »). |

## 3. Vue d'ensemble <!-- kit:overview -->
```mermaid
flowchart TD
    A[Administrateur] --> B{Lessive existante ?}
    B -- non --> C[Créer la lessive + 1re recette (CU-01)]
    B -- oui --> D[Ajouter une recette (CU-02)]
    C --> E{Recette complète, nom et libellé uniques ? (RM-01, RM-03, RM-04..RM-08)}
    D --> E
    E -- non --> F[Refus, rien n'est enregistré]
    E -- oui --> G[Visible immédiatement dans le catalogue (RM-10)]
    G --> H[Utilisateur consulte le catalogue (CU-03)]
    H --> I[Utilisateur consulte une recette + précautions héritées (CU-04, RM-09)]
```

## 4. Cas d'usage <!-- kit:use-cases -->
### CU-01 — Créer une lessive avec sa première recette
**Acteur** administrateur · **Intention** ajouter une nouvelle lessive au catalogue · **Fréquence** occasionnelle
**Scénario nominal :**
1. L'administrateur saisit le nom de la lessive et une description facultative.
2. Il saisit la première recette : libellé, rendement.
3. Il choisit les ingrédients dans le référentiel, chacun avec sa quantité et son unité.
4. Il saisit les étapes de préparation, dans l'ordre.
5. Il valide : la lessive et sa recette sont enregistrées ensemble et visibles dans le catalogue.
**Erreurs :** nom vide ou déjà pris (RM-01), recette incomplète ou invalide (RM-04 à RM-08, RM-13) → refus avec le premier motif rencontré (RM-14) ; ni la lessive ni la recette n'est enregistrée (RM-02).

### CU-02 — Ajouter une recette à une lessive existante
**Acteur** administrateur · **Intention** proposer une variante d'une lessive · **Fréquence** occasionnelle
**Scénario nominal :**
1. L'administrateur choisit une lessive du catalogue.
2. Il saisit la recette comme aux étapes 2 à 4 de CU-01.
3. Il valide : la recette est rattachée à la lessive et visible immédiatement.
**Erreurs :** lessive introuvable, libellé déjà utilisé dans cette lessive (RM-03), recette incomplète ou invalide (RM-04 à RM-08, RM-13) → refus avec le premier motif rencontré (RM-14), rien n'est enregistré.

### CU-03 — Consulter le catalogue des lessives
**Acteur** utilisateur · **Intention** trouver une lessive à fabriquer · **Fréquence** fréquente
**Scénario nominal :**
1. L'utilisateur, identifié ou non, ouvre le catalogue : il voit chaque lessive avec son nom, sa description et le libellé de ses recettes, lessives et recettes par ordre de création.
2. Il choisit une recette (→ CU-04).

### CU-04 — Consulter une recette
**Acteur** utilisateur · **Intention** savoir comment fabriquer la lessive en sécurité · **Fréquence** fréquente
**Scénario nominal :**
1. L'utilisateur, identifié ou non, ouvre une recette : lessive, libellé, rendement, ingrédients avec quantité et unité, étapes dans l'ordre.
2. Il voit les précautions de sécurité de tous les ingrédients de la recette (RM-09).

## 5. Règles métier <!-- kit:business-rules -->
### RM-01 — Nom de lessive unique
- **Énoncé** : une lessive porte un nom non vide (espaces en début et fin retirés), et deux lessives du catalogue ne peuvent pas porter le même nom, la casse et les espaces en début et fin étant ignorés. · **Origine** choix produit · **Sévérité** bloquante
- **S'applique à** : CU-01
- **Exemple** : « Lessive liquide » existe → « lessive liquide  » est refusé.

### RM-02 — Une lessive naît avec une recette
- **Énoncé** : une lessive ne peut être créée qu'avec sa première recette valide ; si la recette est refusée, la lessive n'est pas créée. · **Origine** choix produit · **Sévérité** bloquante
- **S'applique à** : CU-01

### RM-03 — Libellé de recette unique dans sa lessive
- **Énoncé** : deux recettes d'une même lessive ne peuvent pas porter le même libellé (casse et espaces de bord ignorés) ; deux lessives différentes le peuvent. · **Origine** choix produit · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02

### RM-04 — Recette complète
- **Énoncé** : une recette est refusée s'il lui manque un libellé, un rendement, au moins un ingrédient ou au moins une étape ; un libellé ou une étape fait uniquement d'espaces compte comme absent. · **Origine** choix produit · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02

### RM-05 — Ingrédients issus du référentiel
- **Énoncé** : chaque ingrédient d'une recette est choisi dans le référentiel d'ingrédients ; un ingrédient absent du référentiel est refusé. Le référentiel est l'autorité sur les ingrédients et leurs précautions ; le produit le consulte sans le modifier, à partir d'un jeu initial fixe d'ingrédients et de précautions. · **Origine** choix produit, référentiel d'ingrédients · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02

### RM-06 — Dosage d'un ingrédient
- **Énoncé** : chaque ingrédient d'une recette porte une quantité strictement positive et une unité parmi g, kg, ml, l, cuillère à soupe, cuillère à café. · **Origine** choix produit (H1) · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02

### RM-07 — Ingrédient unique dans une recette
- **Énoncé** : un même ingrédient ne peut figurer qu'une fois dans une recette ; une seconde occurrence est refusée. · **Origine** choix produit (H2) · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02

### RM-08 — Rendement
- **Énoncé** : le rendement est une quantité strictement positive, décimale en litres, entière en nombre de lavages ; les quantités de dosage (RM-06) peuvent être décimales. · **Origine** choix produit (H3) · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02

### RM-09 — Précautions héritées des ingrédients
- **Énoncé** : une recette affiche, sans doublon, les précautions que le référentiel attache à chacun de ses ingrédients, deux précautions étant en doublon quand c'est la même précaution du référentiel (non sur la seule identité de texte) ; l'administrateur n'en saisit aucune. · **Origine** choix produit, précautions détenues par le référentiel d'ingrédients · **Sévérité** informative
- **S'applique à** : CU-04
- **Exemple** : recette avec cristaux de soude et percarbonate, tous deux « porter des gants » → la consigne apparaît une seule fois.

### RM-10 — Visibilité immédiate
- **Énoncé** : une lessive ou une recette enregistrée est aussitôt visible dans le catalogue de tous, utilisateurs identifiés ou non. · **Origine** choix produit · **Sévérité** informative
- **S'applique à** : CU-01, CU-02, CU-03

### RM-11 — Catalogue réservé à l'administrateur
- **Énoncé** : seul un administrateur peut créer une lessive ou ajouter une recette ; un utilisateur ne fait que consulter. Le rôle administrateur est attribué par le système d'identité externe ; le produit ne fait que le vérifier. · **Origine** choix produit, rôle détenu par le système d'identité · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02

### RM-12 — Ordre des étapes
- **Énoncé** : les étapes d'une recette sont restituées dans l'ordre où l'administrateur les a saisies. · **Origine** pratique (une recette se suit pas à pas) · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02, CU-04

### RM-13 — Bornes de saisie
- **Énoncé** : nom de lessive et libellé de recette font au plus 128 caractères, une recette compte au plus 128 ingrédients, description et texte de chaque étape font au plus 2048 caractères ; au-delà, refus. · **Origine** choix produit (H4) · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02

### RM-14 — Premier motif de refus
- **Énoncé** : une création refusée renvoie le premier motif rencontré, pas la liste de tous les manquements. · **Origine** choix produit · **Sévérité** informative
- **S'applique à** : CU-01, CU-02

## 6. Données <!-- kit:data -->
| Donnée | Description | Source | Importance |
|---|---|---|---|
| Nom de lessive | Identifie la lessive dans le catalogue | saisie | essentielle |
| Description de lessive | Présentation libre, facultative | saisie | secondaire |
| Libellé de recette | Identifie la variante dans sa lessive | saisie | essentielle |
| Ingrédient | Élément du référentiel | référentiel | essentielle |
| Quantité + unité | Dosage d'un ingrédient dans la recette | saisie | essentielle |
| Étapes | Texte de chaque étape, ordonné | saisie | essentielle |
| Rendement | Quantité + unité (litres ou lavages) | saisie | essentielle |
| Précautions | Union des précautions des ingrédients | calculée depuis le référentiel | essentielle |

## 9. Relations <!-- kit:relations -->
| Amont | Aval |
|---|---|
| Référentiel d'ingrédients : fournit les ingrédients et leurs précautions (jeu initial fixe) | Recettes de lessive : consomment ingrédients et précautions sans les modifier |
| Système d'identité : attribue le rôle administrateur | Création de lessive et de recette : vérifie ce rôle |

## 10. Hors périmètre <!-- kit:out-of-scope -->
| Exclusion | Raison |
|---|---|
| Modification et suppression d'une lessive ou d'une recette | Spec suivante |
| Gestion du référentiel d'ingrédients | Jeu initial fixe en lecture seule ; gestion dans une spec suivante |
| Connexion, comptes, attribution du rôle administrateur | Détenus par le système d'identité externe |
| Recettes créées ou partagées par les utilisateurs | Catalogue édité par l'administrateur |
| Brouillon / publication | Visibilité immédiate retenue (D-02) |
| Ajustement des quantités selon un rendement souhaité | Pas de besoin exprimé |

## 11. Hypothèses <!-- kit:assumptions -->
| # | Hypothèse | À valider par |
|---|---|---|
| H1 | Unités de dosage limitées à g, kg, ml, l, cuillère à soupe, cuillère à café | Product owner |
| H2 | Un ingrédient ne figure qu'une fois par recette | Product owner |
| H3 | Rendement exprimé en litres ou en nombre de lavages | Product owner |
| H4 | « 128 pour les ingrédients » lu comme 128 ingrédients au plus par recette ; nombre d'étapes non borné | Product owner |
| H5 | Un seul administrateur saisit à la main : deux créations simultanées au même nom ne sont pas un cas à traiter | Product owner |

## 12. Questions ouvertes <!-- kit:open-questions -->
<!-- kit:cols n,severity,question,impact,options -->
| # | Severity | Question | Impact | Options |
|---|---|---|---|---|
| Q1 | Major | Les accents comptent-ils dans la comparaison des noms et libellés (RM-01, RM-03) ? | « Lessive à la cendre » vs « Lessive a la cendre » | Ignorés / pris en compte |
| Q2 | Major | Que devient une recette dont un ingrédient est retiré du référentiel ? | Recettes publiées incohérentes | Recette conservée telle quelle / signalée / retrait interdit tant qu'utilisé |

## 13. Décisions <!-- kit:decisions -->
### D-01 — Une lessive regroupe plusieurs recettes
Choix : la lessive est un produit nommé unique ; ses recettes en sont les variantes.
Pourquoi : plusieurs façons de fabriquer une même lessive coexistent.
Rejetés : recette autonome à nom libre (doublons sans regroupement) ; modèle de recette générique multi-produits (pas de besoin).
Liens : RM-01, RM-02, RM-03, CU-01, CU-02

### D-02 — Visibilité immédiate, sans brouillon
Choix : une recette enregistrée est publiée aussitôt.
Pourquoi : catalogue édité par un administrateur seul, pas de circuit de validation.
Rejetés : brouillon puis publication (cycle de vie sans besoin).
Liens : RM-10

### D-03 — Précautions portées par l'ingrédient
Choix : la recette hérite des précautions du référentiel.
Pourquoi : une précaution dépend de l'ingrédient, pas de la recette ; pas d'oubli possible.
Rejetés : champ libre par recette (oubli, incohérence) ; aucune précaution (risque utilisateur).
Liens : RM-05, RM-09
