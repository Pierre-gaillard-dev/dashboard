# Domaine `projects` — Projets & Portfolio

Ce domaine gère les projets (utilisés par le Kanban et le portfolio) et leur contenu multilingue.

## Tables

| Table | Rôle |
| --- | --- |
| `Project` | Un projet : URLs, visibilité, ordre, dates |
| `Tx_project` | Traductions : `slug`, `title`, `meta_title`, `meta_description` |
| `Project_bloc` | Bloc de contenu (`text`, `carousel`, `demo`, `video`), ordonné par `position` |
| `Tx_project_bloc` | Traductions d'un bloc : `title`, `content` |
| `Stack` | Technologie (`title`, `slug`, `color`) |
| `Project_Stack` | Liaison N-N projet ↔ stack |

## Règles métier

### Création d'un projet

- On saisit un **nom**, qui remplit `title` (et le `slug` généré) des traductions **`fr` et `en`**.
- `Project` n'a donc pas de nom propre : le nom affiché est le `title` dans la langue courante, ou en `fr` par défaut.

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

- `Ticket.project_id` et `Label.project_id` : un tableau Kanban par projet ([tickets.md](tickets.md)).
- `Diagram.project_id` : rattachement optionnel ([diagrams.md](diagrams.md)).

## Consommateurs

- Le portfolio Astro (lecture seule, projets publics) : voir [features/portfolio-api.md](../features/portfolio-api.md).
