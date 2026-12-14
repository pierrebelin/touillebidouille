CREATE TABLE laundries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL
        CHECK (length(trim(name)) > 0 AND length(name) <= 128),
    description TEXT
        CHECK (description IS NULL OR length(description) <= 2048)
) STRICT;

CREATE UNIQUE INDEX laundries_name_normalized ON laundries (lower(trim(name)));

CREATE TABLE recipes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    laundry_id INTEGER NOT NULL REFERENCES laundries (id),
    label TEXT NOT NULL
        CHECK (length(trim(label)) > 0 AND length(label) <= 128),
    yield_quantity REAL NOT NULL CHECK (yield_quantity > 0),
    yield_unit TEXT NOT NULL CHECK (yield_unit IN ('litre', 'wash')),
    CHECK (yield_unit <> 'wash' OR yield_quantity = CAST(yield_quantity AS INTEGER))
) STRICT;

CREATE UNIQUE INDEX recipes_label_normalized ON recipes (laundry_id, lower(trim(label)));

CREATE TABLE ingredients (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL
) STRICT;

CREATE TABLE precautions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    text TEXT NOT NULL
) STRICT;

CREATE TABLE ingredient_precautions (
    ingredient_id INTEGER NOT NULL REFERENCES ingredients (id),
    precaution_id INTEGER NOT NULL REFERENCES precautions (id),
    PRIMARY KEY (ingredient_id, precaution_id)
) STRICT;

CREATE TABLE recipe_ingredients (
    recipe_id INTEGER NOT NULL REFERENCES recipes (id),
    ingredient_id INTEGER NOT NULL REFERENCES ingredients (id),
    quantity REAL NOT NULL CHECK (quantity > 0),
    unit TEXT NOT NULL
        CHECK (unit IN ('g', 'kg', 'ml', 'l', 'cuillere_a_cafe', 'cuillere_a_soupe')),
    PRIMARY KEY (recipe_id, ingredient_id)
) STRICT;

CREATE TRIGGER recipe_ingredients_max_on_insert
BEFORE INSERT ON recipe_ingredients
WHEN (SELECT COUNT(*) FROM recipe_ingredients WHERE recipe_id = NEW.recipe_id) >= 128
BEGIN
    SELECT RAISE(ABORT, 'a recipe holds at most 128 ingredients');
END;

CREATE TRIGGER recipe_ingredients_max_on_update
BEFORE UPDATE OF recipe_id ON recipe_ingredients
WHEN NEW.recipe_id <> OLD.recipe_id
    AND (SELECT COUNT(*) FROM recipe_ingredients WHERE recipe_id = NEW.recipe_id) >= 128
BEGIN
    SELECT RAISE(ABORT, 'a recipe holds at most 128 ingredients');
END;

CREATE TABLE recipe_steps (
    recipe_id INTEGER NOT NULL REFERENCES recipes (id),
    position INTEGER NOT NULL CHECK (position >= 1),
    text TEXT NOT NULL
        CHECK (length(trim(text)) > 0 AND length(text) <= 2048),
    PRIMARY KEY (recipe_id, position)
) STRICT;
