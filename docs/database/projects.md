# Domaine `projects` — Projets & Portfolio

Ce domaine gère les projets (utilisés par le Kanban et le portfolio) et leur contenu multilingue.

## Tables

| Table             | Rôle                                                                          |
| ----------------- | ----------------------------------------------------------------------------- |
| `project`         | Un projet : URLs, visibilité, ordre, dates                                    |
| `tx_project`      | Traductions : `slug`, `title`, `meta_title`, `meta_description`               |
| `project_bloc`    | Bloc de contenu (`text`, `carousel`, `demo`, `video`), ordonné par `position` |
| `tx_project_bloc` | Traductions d'un bloc : `title`, `content`                                    |
| `stack`           | Technologie (`title`, `slug`, `color`)                                        |
| `project_stack`   | Liaison N-N projet ↔ stack                                                    |

## Règles métier

### Création d'un projet

- On saisit un **nom**, qui remplit `title` (et le `slug` généré) des traductions **`fr` et `en`**.
- `project` n'a donc pas de nom propre : le nom affiché est le `title` dans la langue courante, ou en `fr` par défaut.

### Publication

- `is_public = false` par défaut : le projet existe dans le dashboard (Kanban, diagrammes) sans être visible dans le portfolio.
- Les `meta_title` / `meta_description` sont **nullable**. L'API refuse de passer `is_public` à `true` si les traductions des langues requises n'ont pas leurs meta remplies.

### Affichage dans le portfolio

- `position` : ordre d'affichage.
- `is_featured` : mise en avant.
- `start_date` / `end_date` : période du projet.

### Blocs

- Ordonnés par `position`, unique par projet.
- Le type **`carousel` n'est pas encore pris en charge** : la gestion des médias (upload, hébergement) sera conçue plus tard. En attendant, les médias (`cover_url`, `integration_url`) sont des URLs.

## Relations avec les autres domaines

- `ticket.project_id` et `label.project_id` : un tableau Kanban par projet ([tickets.md](tickets.md)).
- `diagram.project_id` : rattachement optionnel ([diagrams.md](diagrams.md)).

## Consommateurs

- Le portfolio Astro (lecture seule, projets publics) : voir [features/portfolio-api.md](../features/portfolio-api.md).
