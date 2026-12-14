INSERT INTO ingredients (name) VALUES
    ('Savon de Marseille'),
    ('Cristaux de soude'),
    ('Bicarbonate de soude'),
    ('Percarbonate de soude'),
    ('Acide citrique'),
    ('Vinaigre blanc'),
    ('Eau');

INSERT INTO precautions (text) VALUES
    ('Porter des gants'),
    ('Éviter le contact avec les yeux'),
    ('Tenir hors de portée des enfants');

INSERT INTO ingredient_precautions (ingredient_id, precaution_id)
SELECT i.id, p.id
FROM ingredients i
JOIN precautions p
WHERE i.name IN ('Cristaux de soude', 'Percarbonate de soude')
   OR (i.name = 'Acide citrique'
       AND p.text IN ('Éviter le contact avec les yeux', 'Tenir hors de portée des enfants'));
