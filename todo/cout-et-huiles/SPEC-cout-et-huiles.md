# COUT-ET-HUILES — Huiles essentielles, coût d'une recette et prix en magasin

> Une recette peut contenir des ingrédients facultatifs dosés en gouttes, comme les huiles essentielles. Elle affiche aussi son coût de fabrication, estimé à partir de prix de référence datés, à côté du prix d'une lessive équivalente du commerce. Le but est que l'utilisateur sache si fabriquer sa lessive lui coûte moins cher, et ce que les options ajoutent.

## 1. Contexte <!-- kit:context -->
Des recettes courantes, comme la lessive au savon de Marseille de mapetiteplanete.org, proposent des huiles essentielles facultatives et déconseillées. Le catalogue ne sait pas aujourd'hui les doser ni les signaler. L'utilisateur fabrique sa lessive surtout pour économiser, et ne voit pourtant ni ce qu'elle coûte ni le prix d'une lessive du commerce équivalente.

## 2. Vocabulaire <!-- kit:vocabulary -->
| Terme | Définition |
|---|---|
| Ingrédient facultatif | Ingrédient d'une recette que l'on peut omettre sans manquer la lessive, par exemple les huiles essentielles. |
| Goutte | Unité de dosage ; une goutte vaut 0,05 ml. |
| Prix de référence | Prix d'un ingrédient au kilo ou au litre, avec la date de son relevé. |
| Coût estimé | Coût de fabrication d'une recette calculé à partir des prix de référence. Il est donné sans les ingrédients facultatifs et avec eux. |
| Estimation partielle | Coût estimé qui laisse de côté au moins un ingrédient impossible à chiffrer. |
| Produit de comparaison | Lessive du commerce équivalente à une lessive du catalogue : nom, prix, contenance et date du relevé. |

## 3. Vue d'ensemble <!-- kit:overview -->
```mermaid
flowchart TD
    A[Administrateur] -->|saisit un prix d'ingrédient (CU-07)| P[Prix de référence daté]
    A -->|saisit un produit du commerce (CU-08)| C[Produit de comparaison de la lessive]
    A -->|crée une recette, ingrédients facultatifs, gouttes (CU-01, CU-02)| R[Recette]
    U[Utilisateur] -->|ouvre une recette (CU-06)| R
    R --> Q{Chaque ingrédient a-t-il un prix et une unité convertible ? (RM-24)}
    Q -->|oui| E[Coût estimé, sans et avec les options (RM-23)]
    Q -->|non| EP[Estimation partielle, ingrédients non chiffrés nommés (RM-24)]
    E --> K{Le rendement et la contenance sont-ils dans la même unité ? (RM-26)}
    EP --> K
    C --> K
    K -->|oui| CMP[Coût au litre ou au lavage, face au prix du commerce]
    K -->|non| NC[Pas de comparaison]
```

## 4. Cas d'usage <!-- kit:use-cases -->
### CU-01 — Créer une lessive avec sa première recette
À l'étape 3, l'administrateur peut marquer un ingrédient comme facultatif (RM-20) et le doser en gouttes (RM-06). Il y a un nouveau motif de refus : une recette sans aucun ingrédient obligatoire (RM-04).

### CU-02 — Ajouter une recette à une lessive existante
Mêmes changements que CU-01 : ingrédient facultatif (RM-20), dosage en gouttes (RM-06), refus d'une recette sans ingrédient obligatoire (RM-04).

### CU-06 — Consulter une recette dans un navigateur
Après les étapes, la recette affiche son coût estimé (RM-23, RM-24). Elle affiche aussi la comparaison avec le produit du commerce quand elle est possible (RM-26). Chaque ingrédient facultatif est marqué « facultatif » (RM-20). Les quantités en gouttes s'écrivent selon RM-16.

### CU-07 — Renseigner le prix de référence d'un ingrédient
**Acteur** administrateur · **Intention** permettre l'estimation du coût des recettes · **Fréquence** occasionnelle (à chaque nouveau relevé)
**Scénario nominal :**
1. L'administrateur choisit un ingrédient du référentiel.
2. Il saisit un prix en euros, au kilo ou au litre, et la date du relevé (RM-22).
3. Il valide : le nouveau prix remplace le précédent, et le coût de toutes les recettes qui contiennent l'ingrédient en tient compte aussitôt.
**Erreurs :** ingrédient inconnu, prix nul ou négatif, unité de prix autre que kilo ou litre, date absente ou dans le futur (RM-22) → refus avec le premier motif rencontré (RM-14). Rien n'est enregistré.

### CU-08 — Renseigner le produit de comparaison d'une lessive
**Acteur** administrateur · **Intention** comparer les recettes d'une lessive au commerce · **Fréquence** occasionnelle
**Scénario nominal :**
1. L'administrateur choisit une lessive du catalogue.
2. Il saisit le nom du produit du commerce, son prix en euros, sa contenance (en litres ou en lavages) et la date du relevé (RM-25).
3. Il valide : ce produit remplace le précédent de la lessive, et ses recettes affichent la comparaison (RM-26).
**Erreurs :** lessive introuvable, nom vide, prix ou contenance nuls ou négatifs, nombre de lavages non entier, date absente ou dans le futur (RM-25) → refus avec le premier motif rencontré (RM-14). Rien n'est enregistré.

## 5. Règles métier <!-- kit:business-rules -->
### RM-04 — Recette complète
- **Énoncé** : une recette est refusée s'il lui manque un libellé, un rendement, au moins un ingrédient obligatoire ou au moins une étape. Un libellé ou une étape fait uniquement de blancs compte comme absent. · **Origine** choix produit · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02, CU-06
- **Exemple** : une recette dont le seul ingrédient est une huile essentielle facultative est refusée.

### RM-05 — Ingrédients issus du référentiel
- **Énoncé** : chaque ingrédient d'une recette est choisi dans le référentiel d'ingrédients, et un ingrédient absent du référentiel est refusé. Le référentiel est l'autorité sur les ingrédients et leurs précautions : le produit ne modifie ni la liste des ingrédients ni leurs précautions. Seul le prix de référence d'un ingrédient est renseigné dans le produit (CU-07). · **Origine** choix produit, référentiel d'ingrédients · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02, CU-07

### RM-06 — Dosage d'un ingrédient
- **Énoncé** : chaque ingrédient d'une recette porte une quantité strictement positive et une unité parmi g, kg, ml, l, cuillère à soupe, cuillère à café et goutte. Une quantité en gouttes est entière. · **Origine** choix produit, usage (les huiles essentielles se dosent à la goutte) · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02
- **Exemple** : 15 gouttes, accepté ; 2,5 gouttes, refusé.

### RM-11 — Catalogue réservé à l'administrateur
- **Énoncé** : seul un administrateur peut créer une lessive, ajouter une recette, renseigner un prix de référence ou un produit de comparaison. Si quelqu'un d'autre le tente, sa demande est refusée et rien n'est enregistré. Les autres utilisateurs ne font que consulter. Le rôle administrateur est attribué par le système d'identité externe ; le produit ne fait que le vérifier. · **Origine** choix produit, rôle détenu par le système d'identité · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02, CU-07, CU-08

### RM-16 — Écriture des quantités et des unités
- **Énoncé** : une quantité s'écrit avec une virgule décimale et sans décimale nulle (« 2 », « 1,5 »). Les unités de dosage s'écrivent « g », « kg », « ml », « l », « c. à soupe », « c. à café » et « goutte(s) », accordée au nombre. Le rendement s'écrit en « litre(s) » ou « lavage(s) », accordé au nombre. Un montant s'écrit en euros, avec deux décimales et une virgule, arrondi au centime le plus proche (demi-centime arrondi au centime supérieur) une fois le calcul terminé (« 0,62 € »). · **Origine** usage français · **Sévérité** bloquante
- **S'applique à** : CU-06
- **Exemple** : « 1 goutte », « 15 gouttes », « 2 litres », « 0,62 € ».

### RM-20 — Ingrédient facultatif
- **Énoncé** : l'administrateur peut marquer comme facultatif n'importe quel ingrédient d'une recette. La recette l'affiche avec la mention « facultatif ». Ses précautions figurent dans l'encadré de sécurité comme celles des autres ingrédients (RM-09). · **Origine** choix produit, pratique (une huile essentielle s'omet) · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02, CU-06

### RM-21 — Huile essentielle de lavande au référentiel
- **Énoncé** : le jeu initial du référentiel comprend l'ingrédient « Huile essentielle de lavande vraie ». Il porte deux précautions : « Tenir hors de portée des enfants », déjà existante, et la nouvelle « Déconseillé aux peaux sensibles, aux jeunes enfants et aux femmes enceintes ». · **Origine** pratique (précautions d'usage des huiles essentielles), source mapetiteplanete.org · **Sévérité** bloquante
- **S'applique à** : CU-01, CU-02, CU-06

### RM-22 — Prix de référence d'un ingrédient
- **Énoncé** : un prix de référence est un montant en euros strictement positif. Il s'exprime au kilo ou au litre et porte une date de relevé, qui ne peut pas être dans le futur. Un ingrédient a au plus un prix de référence, et le dernier saisi remplace le précédent. · **Origine** choix produit · **Sévérité** bloquante
- **S'applique à** : CU-07

### RM-23 — Coût estimé d'une recette
- **Énoncé** : le coût estimé d'une recette est la somme, pour chaque ingrédient, de sa quantité convertie dans l'unité de son prix, multipliée par ce prix. Les conversions sont : 1 kg = 1000 g ; 1 l = 1000 ml ; 1 c. à soupe = 15 ml ; 1 c. à café = 5 ml ; 1 goutte = 0,05 ml. La recette affiche deux coûts : sans les ingrédients facultatifs, et avec eux. Le second n'apparaît que si la recette a un ingrédient facultatif chiffré. Elle affiche aussi la date du plus ancien prix utilisé. · **Origine** choix produit · **Sévérité** bloquante
- **S'applique à** : CU-06
- **Exemple** : 50 g de savon à 12 €/kg, 30 g de bicarbonate à 3 €/kg et 2 l d'eau à 0,004 €/l donnent « 0,70 € ». Avec 15 gouttes d'huile à 900 €/l, on obtient « 1,37 € avec options ».

### RM-24 — Estimation partielle
- **Énoncé** : un ingrédient sans prix de référence n'est pas chiffré. Il en va de même quand son unité de dosage ne se convertit pas dans l'unité de son prix (poids contre volume). Le coût est alors calculé sur les autres ingrédients et affiché avec la mention « estimation partielle », suivie du nom de chaque ingrédient non chiffré. Une recette dont aucun ingrédient n'est chiffré n'affiche ni coût ni comparaison. · **Origine** choix produit · **Sévérité** bloquante
- **S'applique à** : CU-06
- **Exemple** : 1 c. à soupe de cristaux de soude, alors que leur prix est au kilo → « estimation partielle — non chiffré : Cristaux de soude ».

### RM-25 — Produit de comparaison d'une lessive
- **Énoncé** : une lessive a au plus un produit de comparaison. Il porte un nom non vide d'au plus 128 caractères (un nom fait uniquement de blancs compte comme vide), un prix en euros strictement positif, une contenance strictement positive (décimale en litres, entière en lavages) et une date de relevé qui ne peut pas être dans le futur. Le dernier saisi remplace le précédent. · **Origine** choix produit · **Sévérité** bloquante
- **S'applique à** : CU-08

### RM-26 — Comparaison avec le commerce
- **Énoncé** : quand le rendement de la recette et la contenance du produit de comparaison sont dans la même unité (litre ou lavage), la recette affiche son coût sans options et le prix du produit, tous deux ramenés à cette unité. Elle affiche aussi le nom du produit et la date de son relevé. Sans produit de comparaison, ou avec des unités différentes, aucune comparaison n'est affichée. · **Origine** choix produit · **Sévérité** bloquante
- **S'applique à** : CU-06
- **Exemple** : recette à 0,70 € pour 2 litres ; produit à 4,89 € pour 2 litres → « 0,35 € le litre, contre 2,45 € le litre pour Lessive liquide au savon de Marseille Auchan (relevé du 14/12/2026) ».

## 6. Données <!-- kit:data -->
| Donnée | Description | Source | Importance |
|---|---|---|---|
| Prix de référence | Montant en euros, unité (kilo ou litre), date du relevé, par ingrédient | saisie | essentielle |
| Ingrédient facultatif | Marque portée par un ingrédient dans une recette | saisie | essentielle |
| Coût estimé | Sans options et avec options, date du plus ancien prix, ingrédients non chiffrés | calculée | essentielle |
| Produit de comparaison | Nom, prix, contenance avec son unité, date du relevé, par lessive | saisie | essentielle |
| Prix ramené à l'unité | Coût de la recette et prix du produit, par litre ou par lavage | calculée | secondaire |

## 8. Comportements transverses <!-- kit:cross-cutting -->
### Recalcul à la consultation
Le coût et la comparaison ne sont pas figés dans la recette : chaque consultation les calcule avec les prix en vigueur. Un nouveau prix (CU-07, CU-08) se voit donc aussitôt sur toutes les recettes concernées.

## 9. Relations <!-- kit:relations -->
| Amont | Aval |
|---|---|
| Référentiel d'ingrédients (ingrédients, précautions) | Recettes, encadré de sécurité, coût estimé |
| Système d'identité (rôle administrateur, RM-11) | Saisie des prix et des produits de comparaison (CU-07, CU-08) |

## 10. Hors périmètre <!-- kit:out-of-scope -->
| Exclusion | Raison |
|---|---|
| Relevé automatique des prix chez des enseignes | Prix de référence saisi retenu (D-07) |
| Fourchette de prix (bas–haut) par ingrédient | Un seul prix daté suffit à une estimation |
| Masse d'une cuillère par ingrédient (conversion poids–volume) | Estimation partielle retenue (D-08) |
| Plusieurs produits de comparaison par lessive | Un seul produit par lessive retenu (D-09) |
| Historique des prix | Seul le prix en vigueur compte |
| Coût de l'énergie (ébullition) et du contenant | Montants marginaux, impossibles à estimer de façon fiable |
| Autres huiles essentielles que la lavande vraie | La gestion du référentiel reste hors périmètre |

## 11. Hypothèses <!-- kit:assumptions -->
| # | Hypothèse | À valider par |
|---|---|---|
| H1 | Une goutte vaut 0,05 ml (20 gouttes par ml, valeur d'usage en pharmacie) | utilisateur |
| H2 | Coût et comparaison sont visibles de tous, utilisateurs identifiés ou non, comme le reste de la recette (RM-10) | utilisateur |

## 12. Questions ouvertes <!-- kit:open-questions -->
<!-- kit:cols n,severity,question,impact,options -->
| # | Severity | Question | Impact | Options |
|---|---|---|---|---|
| Q1 | Major | À partir de quel âge un prix doit-il être signalé comme ancien ? | Un coût affiché sur des prix vieux de plusieurs années induit en erreur | Jamais (seule la date est affichée) ; mention « prix à actualiser » au-delà de 12 mois |
| Q2 | Major | Une comparaison (RM-26) qui repose sur un coût sans options partiel porte-t-elle aussi la mention « estimation partielle » ? | La comparaison paraîtrait plus favorable qu'elle ne l'est | La mention est répétée (recommandé) ; pas de comparaison quand le coût est partiel |
| Q3 | Major | Un ingrédient facultatif non chiffré rend-il partiel le seul coût « avec options », le coût sans options restant complet ? | Mention partielle affichée à tort ou omise | Oui (recommandé) ; les deux coûts deviennent partiels |
| Q4 | Major | Si aucun ingrédient obligatoire n'est chiffré mais qu'un ingrédient facultatif l'est, faut-il masquer le coût sans options et la comparaison ? | Affichage d'un coût sans options à « 0,00 € » | Oui, seul le coût « avec options », partiel, est affiché (recommandé) ; on affiche « 0,00 € » avec la mention partielle |
| Q5 | Major | La date du plus ancien prix (RM-23) tient-elle compte des prix des ingrédients facultatifs ? | La date affichée pour le coût sans options peut être trop ancienne | Une seule date pour tous les prix utilisés (recommandé) ; une date par coût |

## 13. Décisions <!-- kit:decisions -->
### D-06 — Ingrédient facultatif plutôt que variante
Choix : n'importe quel ingrédient d'une recette peut être marqué facultatif, et la recette donne un coût sans et avec options.
Pourquoi : les sources présentent les huiles essentielles comme une option de la même recette, pas comme une autre recette.
Rejetés : ingrédient ordinaire avec une variante sans huile (doublon de recettes) ; unité ml sans marque (option invisible).
Liens : RM-04, RM-20, RM-23

### D-07 — Prix de référence saisi et daté
Choix : l'administrateur saisit un prix par ingrédient, au kilo ou au litre, avec sa date.
Pourquoi : une estimation simple, que l'on peut vérifier et dont on voit l'âge.
Rejetés : fourchette bas–haut (double saisie, affichage moins lisible) ; relevé automatique (dépend de sources externes instables).
Liens : RM-05, RM-22, CU-07

### D-08 — Estimation partielle plutôt que conversion poids–volume
Choix : un dosage impossible à convertir dans l'unité du prix rend l'estimation partielle, avec l'ingrédient nommé.
Pourquoi : on évite de gérer la masse d'une cuillère par ingrédient, et l'utilisateur sait ce qui manque.
Rejetés : masse d'une cuillère par ingrédient (donnée de plus à renseigner) ; aucun coût dès qu'un ingrédient manque (perte d'information).
Liens : RM-23, RM-24

### D-09 — Un produit de comparaison par lessive, ramené à l'unité
Choix : un seul produit du commerce par lessive, comparé au litre ou au lavage selon le rendement de chaque recette.
Pourquoi : la lessive est le produit que l'on compare ; ses recettes en sont des variantes (D-01).
Rejetés : produit par recette (saisie répétée) ; plusieurs produits par lessive (affichage chargé, pas de besoin).
Liens : RM-25, RM-26, CU-08

## 14. Points techniques <!-- kit:technical-points -->
<!-- kit:cols n,point,raised-by -->
| # | Point | Raised by |
|---|---|---|
| T1 | L'unité « goutte », la marque « facultatif » et les nouvelles données s'ajoutent à un catalogue déjà rempli, et les recettes existantes doivent rester valides | RM-06, RM-20, RM-22, RM-25 |
| T2 | Aucune page de saisie administrateur n'existe aujourd'hui ; la manière de saisir CU-07 et CU-08 reste à choisir | CU-07, CU-08 |
| T3 | Les calculs de montant ne doivent pas accumuler d'erreurs d'arrondi | RM-23, RM-26 |
