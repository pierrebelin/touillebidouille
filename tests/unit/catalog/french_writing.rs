use touillebidouille::adapters::french_writing::{write_dosage, write_quantity, write_yield};
use touillebidouille::domain::catalog::{DosageUnit, RecipeYield, YieldUnit};

fn recipe_yield(quantity: f64, unit: YieldUnit) -> RecipeYield {
    RecipeYield { quantity, unit }
}

#[test]
fn should_drop_decimals_when_quantity_is_whole() {
    assert_eq!(write_quantity(2.0), "2");
}

#[test]
fn should_use_decimal_comma_when_quantity_is_fractional() {
    assert_eq!(write_quantity(1.5), "1,5");
}

#[test]
fn should_round_to_two_decimals_when_quantity_has_more() {
    assert_eq!(write_quantity(0.3333), "0,33");
}

#[test]
fn should_abbreviate_spoons_when_unit_is_a_spoon() {
    assert_eq!(write_dosage(1.0, DosageUnit::Tablespoon), "1 c. à soupe");
    assert_eq!(write_dosage(2.0, DosageUnit::Teaspoon), "2 c. à café");
}

#[test]
fn should_write_singular_yield_when_quantity_is_below_two() {
    assert_eq!(write_yield(&recipe_yield(1.0, YieldUnit::Wash)), "1 lavage");
    assert_eq!(write_yield(&recipe_yield(1.5, YieldUnit::Litre)), "1,5 litre");
}

#[test]
fn should_write_plural_yield_when_quantity_is_two_or_more() {
    assert_eq!(write_yield(&recipe_yield(2.0, YieldUnit::Litre)), "2 litres");
    assert_eq!(write_yield(&recipe_yield(20.0, YieldUnit::Wash)), "20 lavages");
}

#[test]
fn should_write_smallest_quantity_when_positive_quantity_rounds_to_zero() {
    assert_eq!(write_quantity(0.004), "0,01");
}

#[test]
fn should_agree_yield_with_written_value_when_rounding_reaches_two() {
    assert_eq!(write_yield(&recipe_yield(1.999, YieldUnit::Litre)), "2 litres");
}
