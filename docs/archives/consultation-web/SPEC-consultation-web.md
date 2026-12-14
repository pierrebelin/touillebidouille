# CONSULTATION-WEB — Consulter le catalogue dans un navigateur

> Les utilisateurs consultent le catalogue des lessives et chaque recette depuis un navigateur, sur téléphone comme sur ordinateur, avec les précautions de sécurité en tête de recette. La spec durcit aussi la comparaison des noms et libellés (casse et accents ignorés sur toutes les lettres) et la notion de texte blanc, pour que le catalogue affiché ne montre ni doublon ni étape vide.

## 1. Contexte <!-- kit:context -->
CREATION-LESSIVE a livré la consultation du catalogue (CU-03) et d'une recette (CU-04), mais rien ne permet à un utilisateur de les voir : sans interface, le catalogue n'a pas de lecteur. La revue de cette livraison a aussi montré que deux lessives « Lessive Écologique » et « lessive écologique » coexistent, et qu'une étape faite d'une tabulation est publiée : ces défauts deviendraient visibles dès l'affichage.

## 2. Vocabulaire <!-- kit:vocabulary -->
| Terme | Définition |
|---|---|
| Blanc | Tout caractère d'espacement typographique : espace, tabulation, retour à la ligne, espace insécable et autres espaces Unicode. |
| Forme comparée | Un nom ou un libellé débarrassé de ses blancs de bord, ses blancs intérieurs successifs réduits à un seul, sans casse ni accents ; deux textes de même forme comparée sont des doublons. |
| Encadré de sécurité | Zone mise en évidence en tête de recette qui regroupe ses précautions (RM-09). |

Lessive, recette, rendement, précaution, référentiel d'ingrédients : définis par CREATION-LESSIVE.

## 3. Vue d'ensemble <!-- kit:overview -->
```mermaid
flowchart TD
    A[Utilisateur, identifié ou non] --> B[Page catalogue (CU-05)]
    B --> C{Lessive affichable ? (RM-02, RM-04)}
    C -- non --> X[Masquée]
    C -- oui --> D[Lessive : nom, description, libellés de recettes]
    D --> E[Page recette (CU-06)]
    E --> F{Recette trouvée et complète ?}
    F -- non --> G[Message d'indisponibilité + retour au catalogue (RM-19)]
    F -- oui --> H{Précautions ? (RM-09)}
    H -- oui --> I[Encadré de sécurité en tête (RM-15)]
    H -- non --> J[Pas d'encadré (RM-15)]
    I --> K[Rendement, ingrédients dosés, étapes dans l'ordre (RM-16, RM-12)]
    J --> K
    K --> B
```

## 4. Cas d'usage <!-- kit:use-cases -->
### CU-05 — Consulter le catalogue dans un navigateur
**Acteur** utilisateur, identifié ou non · **Intention** choisir une lessive à fabriquer · **Fréquence** fréquente
**Scénario nominal :**
1. L'utilisateur ouvre l'adresse du catalogue.
2. Il voit chaque lessive affichable avec son nom, sa description si elle existe et le libellé de chacune de ses recettes, dans l'ordre de CU-03.
3. Il choisit un libellé de recette et arrive sur la page de cette recette (→ CU-06).

**Variantes :** catalogue sans lessive affichable → message « Aucune lessive n'est encore disponible » (RM-18).

### CU-06 — Consulter une recette dans un navigateur
**Acteur** utilisateur, identifié ou non · **Intention** fabriquer la lessive en sécurité, pas à pas · **Fréquence** fréquente
**Scénario nominal :**
1. L'utilisateur ouvre une recette depuis le catalogue ou depuis une adresse enregistrée.
2. Il voit le nom de la lessive et le libellé de la recette.
3. Il voit l'encadré de sécurité avant toute autre information de fabrication (RM-15).
4. Il voit le rendement, puis les ingrédients avec leur quantité et leur unité (RM-16), puis les étapes numérotées dans l'ordre (RM-12).
5. Il revient au catalogue par un lien.

**Erreurs :** recette inexistante ou masquée parce qu'incomplète → RM-19.

## 5. Règles métier <!-- kit:business-rules -->
### RM-01 — Nom de lessive unique
- **Énoncé** : une lessive porte un nom qui n'est pas fait que de blancs, et deux lessives du catalogue ne peuvent pas porter des noms de même forme comparée. · **Origine** choix produit (remplace RM-01 de CREATION-LESSIVE) · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-05
- **Exemple** : « Lessive Écologique » existe → « lessive écologique », « LESSIVE ECOLOGIQUE », « Lessive  écologique » (deux espaces) et « Lessive écologique » suivie d'une tabulation sont refusés.

### RM-03 — Libellé de recette unique dans sa lessive
- **Énoncé** : deux recettes d'une même lessive ne peuvent pas porter des libellés de même forme comparée ; deux lessives différentes le peuvent. · **Origine** choix produit (remplace RM-03 de CREATION-LESSIVE) · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02, CU-05
- **Exemple** : « À froid » existe dans la lessive → « à froid » et « A froid » y sont refusés.

### RM-04 — Recette complète
- **Énoncé** : une recette est refusée s'il lui manque un libellé, un rendement, au moins un ingrédient ou au moins une étape ; un libellé ou une étape fait uniquement de blancs compte comme absent. · **Origine** choix produit (remplace RM-04 de CREATION-LESSIVE) · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02, CU-05, CU-06
- **Exemple** : une étape faite d'une tabulation ou d'espaces insécables est refusée.

### RM-15 — Précautions en tête de recette
- **Énoncé** : les précautions d'une recette (RM-09) sont affichées dans un encadré de sécurité placé avant le rendement, les ingrédients et les étapes ; une recette sans précaution n'affiche pas d'encadré. · **Origine** choix produit (sécurité de l'utilisateur) · **Sévérité** bloquante
- **S'applique à** : CU-06

### RM-16 — Écriture des quantités et des unités
- **Énoncé** : une quantité s'écrit avec une virgule décimale et sans décimale nulle (« 2 », « 1,5 ») ; les unités de dosage s'écrivent « g », « kg », « ml », « l », « c. à soupe », « c. à café » ; le rendement s'écrit en « litre(s) » ou « lavage(s) », accordé au nombre. · **Origine** usage français · **Sévérité** bloquante
- **S'applique à** : CU-06
- **Exemple** : 1 cuillère à soupe de cristaux de soude → « 1 c. à soupe » ; rendement 2 litres → « 2 litres » ; 1 lavage → « 1 lavage ».

### RM-17 — Lecture sur téléphone et ordinateur
- **Énoncé** : le catalogue et une recette se lisent sans défilement horizontal ni zoom, sur un écran de téléphone comme d'ordinateur. · **Origine** pratique (on fabrique la lessive le téléphone à la main) · **Sévérité** bloquante
- **S'applique à** : CU-05, CU-06

### RM-18 — Catalogue vide
- **Énoncé** : un catalogue sans lessive affichable montre le message « Aucune lessive n'est encore disponible » au lieu d'une liste vide. · **Origine** choix produit · **Sévérité** informative
- **S'applique à** : CU-05

### RM-19 — Recette indisponible
- **Énoncé** : une recette inexistante, ou masquée parce qu'incomplète (RM-04), affiche « Cette recette n'existe pas ou n'est plus disponible » et un lien vers le catalogue. · **Origine** choix produit · **Sévérité** bloquante
- **S'applique à** : CU-06

## 6. Données <!-- kit:data -->
| Donnée | Description | Source | Importance |
|---|---|---|---|
| Forme comparée d'un nom ou libellé | Sert à détecter les doublons (RM-01, RM-03) | calculée | essentielle |
| Adresse d'une recette | Permet de rouvrir une recette sans repasser par le catalogue | calculée | secondaire |

## 8. Comportements transverses <!-- kit:cross-cutting -->
### Règles durcies appliquées dès cette spec
RM-01, RM-03 et RM-04 durcies s'imposent à tout enregistrement du catalogue dès la livraison de cette spec, quelle que soit sa voie d'entrée, sans attendre CU-01 et CU-02 : une lessive ou une recette qui les viole est refusée et n'est pas enregistrée. Le catalogue n'a encore aucune voie de saisie : aucune donnée existante ne les contredit (H1).

## 9. Relations <!-- kit:relations -->
| Amont | Aval |
|---|---|
| Catalogue des lessives (CU-03, CU-04 de CREATION-LESSIVE) | Pages catalogue et recette (CU-05, CU-06) |
| Référentiel d'ingrédients (précautions, RM-09) | Encadré de sécurité (RM-15) |
| Règles de saisie durcies (RM-01, RM-03, RM-04) | Tout enregistrement du catalogue dès cette spec, puis création d'une lessive et ajout d'une recette (CU-01, CU-02) |

## 10. Hors périmètre <!-- kit:out-of-scope -->
| Exclusion | Raison |
|---|---|
| Saisie d'une lessive ou d'une recette dans le navigateur (CU-01, CU-02) | Spec suivante |
| Impression d'une recette | Pas de besoin exprimé |
| Recherche ou filtre dans le catalogue | Catalogue encore petit |
| Langue autre que le français | Public francophone |
| Connexion | Consultation ouverte à tous (RM-10) |

## 11. Hypothèses <!-- kit:assumptions -->
| # | Hypothèse | À valider par |
|---|---|---|
| H1 | Aucune donnée de production n'existe : le durcissement de RM-01, RM-03 et RM-04 ne demande pas de reprise de données | Product owner |
| H2 | Les accents ignorés couvrent aussi les ligatures (« œ » = « oe ») | Product owner |

## 12. Questions ouvertes <!-- kit:open-questions -->
<!-- kit:cols n,severity,question,impact,options -->
| # | Severity | Question | Impact | Options |
|---|---|---|---|---|
| Q1 | Major | À la lecture, une étape faite de blancs parmi des étapes réelles est-elle masquée seule, la recette restant affichée ? | Recettes déjà mal formées (CU-05, CU-06, RM-04) | Étape masquée / recette masquée |
| Q2 | Major | Deux lessives enregistrées de même forme comparée sont-elles toutes deux affichées (RM-01 ne valant qu'à l'enregistrement) ? | Doublons visibles dans le catalogue (CU-05) | Les deux affichées / seule la plus ancienne |
| Q3 | Major | Une description faite uniquement de blancs est-elle traitée comme absente, donc non affichée ? | Zone vide affichée (CU-05) | Absente / affichée telle quelle |
| Q4 | Major | Une quantité est-elle affichée arrondie à 2 décimales au plus ? | « 0,333333 g » affiché (RM-16) | Arrondie à 2 décimales / valeur exacte |
| Q5 | Major | Un rendement décimal entre 1 et 2 s'écrit-il au singulier (« 1,5 litre ») ? | Accord du rendement (RM-16) | Singulier / « 1,5 litres » |
| Q6 | Major | Un nom ou un libellé s'affiche-t-il tel que saisi (blancs de bord retirés) plutôt qu'en forme réduite (blancs intérieurs fusionnés) ? | Texte affiché (RM-01, RM-03, CU-05, CU-06) | Tel que saisi / forme réduite |

## 13. Décisions <!-- kit:decisions -->
### D-04 — Doublons jugés sans casse ni accents
Choix : deux noms ou libellés de même forme comparée sont des doublons (ferme Q1 de CREATION-LESSIVE).
Pourquoi : « Lessive à la cendre » et « Lessive a la cendre » désignent la même lessive ; un catalogue saisi à la main en garderait les deux.
Rejetés : accents pris en compte (doublons par faute de frappe) ; casse limitée aux lettres sans accent (contraire à RM-01).
Liens : RM-01, RM-03

### D-05 — Sécurité avant fabrication
Choix : l'encadré de sécurité précède toute information de fabrication et disparaît quand il est vide.
Pourquoi : les précautions doivent être lues avant de manipuler un produit irritant.
Rejetés : précautions après les étapes (lues trop tard) ; mention « aucune précaution particulière » (rassure à tort).
Liens : RM-15

## 14. Points techniques <!-- kit:technical-points -->
<!-- kit:cols n,point,raised-by -->
| # | Point | Raised by |
|---|---|---|
| T1 | La comparaison sans casse ni accents sur toutes les lettres et les blancs Unicode dépasse ce que la base de données fait seule | RM-01, RM-03, RM-04 |
| T2 | L'interface consomme les deux consultations existantes ; mode de rendu (pages servies ou application dans le navigateur) à choisir | CU-05, CU-06 |
| T3 | L'unité « cuillère à soupe » circule aujourd'hui sous deux codes différents selon la couche | RM-16 |
