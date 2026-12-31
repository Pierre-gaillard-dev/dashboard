-- Les projets créés avant la colonne gardent la couleur que leur rang leur donnait dans l'app
-- desktop : bleu, cuivre, sarcelle, puis de nouveau bleu.
UPDATE "project" AS p
SET "color" = (ARRAY['blue', 'copper', 'teal']::"project_color"[])[ranked."rank" % 3 + 1]
FROM (
  SELECT "id", (row_number() OVER (ORDER BY "position", "created_at") - 1)::int AS "rank"
  FROM "project"
) AS ranked
WHERE p."id" = ranked."id";
