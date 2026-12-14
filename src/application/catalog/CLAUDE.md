# ListLaundries

Cas d'usage de lecture du catalogue : rend les lessives visibles avec leurs recettes complètes (`ListLaundries`, `Laundry::visible()`).

<!-- kit:rules -->
| Id | Rule | Test |
|---|---|---|
| RM-02 | Une lessive sans recette complète n'est pas rendue. | `list_laundries.should_hide_laundry_when_it_has_no_complete_recipe` |
| RM-04 | Une recette sans ingrédient ou sans étape n'est pas rendue ; les recettes complètes le sont, dans l'ordre du port. | `list_laundries.should_hide_recipe_when_it_has_no_ingredient`, `list_laundries.should_hide_recipe_when_it_has_no_step`, `list_laundries.should_return_laundries_with_their_recipes_when_every_recipe_is_complete` |
| RM-04 | `GetRecipe` : une recette absente, sans ingrédient ou sans étape est introuvable (`CatalogError::RecipeNotFound`). | `get_recipe.should_refuse_with_recipe_not_found_when_recipe_does_not_exist`, `get_recipe.should_refuse_with_recipe_not_found_when_recipe_has_no_ingredient`, `get_recipe.should_refuse_with_recipe_not_found_when_recipe_has_no_step` |
| RM-09 | Les précautions d'une recette sont l'union de celles de ses ingrédients, une fois par identifiant, dans l'ordre de première apparition ; deux identifiants de même texte restent distincts (`Recipe::precautions`). | `get_recipe.should_list_each_precaution_once_when_ingredients_share_it`, `get_recipe.should_keep_both_precautions_when_same_text_has_different_ids` |
| RM-12 | Une recette complète est rendue avec ses étapes dans l'ordre du port (triées par position par l'adaptateur, le domaine ne trie pas). | `get_recipe.should_return_recipe_with_ingredients_and_steps_when_recipe_is_complete` |

<!-- kit:flow -->
1. Lit `LaundryCatalog::list_laundries` (ordre de création conservé).
2. Garde `Laundry::visible()` de chaque lessive.

`GetRecipe` : lit `LaundryCatalog::find_recipe` ; absente ou `!Recipe::is_complete()` → `RecipeNotFound`.

<!-- kit:events -->
Aucun : lecture seule.
