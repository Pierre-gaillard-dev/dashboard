-- Données de départ : langues et statuts par défaut du Kanban.
INSERT INTO "language" ("code", "name") VALUES
  ('fr', 'Français'),
  ('en', 'English')
ON CONFLICT DO NOTHING;
--> statement-breakpoint
INSERT INTO "status" ("slug", "name", "category", "position", "color") VALUES
  ('todo', 'À faire', 'todo', 0, '#94a3b8'),
  ('in-progress', 'En cours', 'in_progress', 1, '#3b82f6'),
  ('done', 'Terminé', 'done', 2, '#22c55e')
ON CONFLICT DO NOTHING;
