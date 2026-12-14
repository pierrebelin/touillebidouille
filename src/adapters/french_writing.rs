use crate::domain::catalog::{DosageUnit, RecipeYield, YieldUnit};

const SMALLEST_QUANTITY: f64 = 0.01;

fn round_quantity(quantity: f64) -> f64 {
    let rounded = (quantity * 100.0).round() / 100.0;
    if quantity > 0.0 && rounded == 0.0 {
        SMALLEST_QUANTITY
    } else {
        rounded
    }
}

pub fn write_quantity(quantity: f64) -> String {
    round_quantity(quantity).to_string().replace('.', ",")
}

pub fn write_dosage_unit(unit: DosageUnit) -> &'static str {
    match unit {
        DosageUnit::Gram => "g",
        DosageUnit::Kilogram => "kg",
        DosageUnit::Millilitre => "ml",
        DosageUnit::Litre => "l",
        DosageUnit::Tablespoon => "c. à soupe",
        DosageUnit::Teaspoon => "c. à café",
    }
}

pub fn write_dosage(quantity: f64, unit: DosageUnit) -> String {
    format!("{} {}", write_quantity(quantity), write_dosage_unit(unit))
}

pub fn write_yield(recipe_yield: &RecipeYield) -> String {
    let written = round_quantity(recipe_yield.quantity);
    let plural = written >= 2.0;
    let unit = match (recipe_yield.unit, plural) {
        (YieldUnit::Litre, false) => "litre",
        (YieldUnit::Litre, true) => "litres",
        (YieldUnit::Wash, false) => "lavage",
        (YieldUnit::Wash, true) => "lavages",
    };
    format!("{} {}", write_quantity(recipe_yield.quantity), unit)
}
