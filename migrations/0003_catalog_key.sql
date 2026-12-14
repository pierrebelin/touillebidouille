-- La collation `catalog_key` est enregistrée par `adapters::sqlite` sur chaque connexion.
DROP INDEX laundries_name_normalized;
DROP INDEX recipes_label_normalized;

CREATE UNIQUE INDEX recipes_label_key ON recipes (laundry_id, label COLLATE catalog_key);

CREATE TRIGGER recipes_label_not_blank_on_insert
BEFORE INSERT ON recipes
WHEN NEW.label = '' COLLATE catalog_key
BEGIN
    SELECT RAISE(ABORT, 'a recipe label cannot be blank');
END;

CREATE TRIGGER recipes_label_not_blank_on_update
BEFORE UPDATE OF label ON recipes
WHEN NEW.label = '' COLLATE catalog_key
BEGIN
    SELECT RAISE(ABORT, 'a recipe label cannot be blank');
END;

CREATE TRIGGER recipe_steps_text_not_blank_on_insert
BEFORE INSERT ON recipe_steps
WHEN NEW.text = '' COLLATE catalog_key
BEGIN
    SELECT RAISE(ABORT, 'a recipe step cannot be blank');
END;

CREATE TRIGGER recipe_steps_text_not_blank_on_update
BEFORE UPDATE OF text ON recipe_steps
WHEN NEW.text = '' COLLATE catalog_key
BEGIN
    SELECT RAISE(ABORT, 'a recipe step cannot be blank');
END;

CREATE UNIQUE INDEX laundries_name_key ON laundries (name COLLATE catalog_key);

CREATE TRIGGER laundries_name_not_blank_on_insert
BEFORE INSERT ON laundries
WHEN NEW.name = '' COLLATE catalog_key
BEGIN
    SELECT RAISE(ABORT, 'a laundry name cannot be blank');
END;

CREATE TRIGGER laundries_name_not_blank_on_update
BEFORE UPDATE OF name ON laundries
WHEN NEW.name = '' COLLATE catalog_key
BEGIN
    SELECT RAISE(ABORT, 'a laundry name cannot be blank');
END;
