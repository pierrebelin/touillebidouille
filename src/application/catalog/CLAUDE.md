# ListLaundries

Cas d'usage de lecture du catalogue : rend les lessives visibles avec leurs recettes complètes (`ListLaundries`, `Laundry::visible()`).

<!-- kit:rules -->
| Id | Rule | Test |
|---|---|---|
| RM-02 | Une lessive sans recette complète n'est pas rendue. | `list_laundries.should_hide_laundry_when_it_has_no_complete_recipe` |
| RM-04 | Une recette sans ingrédient ou sans étape n'est pas rendue ; les recettes complètes le sont, dans l'ordre du port. | `list_laundries.should_hide_recipe_when_it_has_no_ingredient`, `list_laundries.should_hide_recipe_when_it_has_no_step`, `list_laundries.should_return_laundries_with_their_recipes_when_every_recipe_is_complete` |

<!-- kit:flow -->
1. Lit `LaundryCatalog::list_laundries` (ordre de création conservé).
2. Garde `Laundry::visible()` de chaque lessive.

<!-- kit:events -->
Aucun : lecture seule.
