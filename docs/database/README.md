# Base de données

> **Source de vérité : le schéma Drizzle** de l'API ([apps/api/docs/database.md](../../apps/api/docs/database.md)).
> [schema.dbml](schema.dbml) en est **généré** pour la lecture et la visualisation (dbdiagram.io), et ne se modifie pas à la main.
> Régénérer : `pnpm --filter @dashboard/api db:dbml`.
>
> Les pages de ce dossier expliquent le _pourquoi_ et les règles métier.

## Principes

- Une instance **PostgreSQL unifiée**.
- Un **schéma unique `public`**, sans schémas PostgreSQL séparés, pour garder la portabilité (SQLite, MySQL) et simplifier l'intégration avec les ORM ([ADR 0002](../decisions/0002-schema-postgres-unique.md)).
- Les domaines sont regroupés par **`TableGroup`** en DBML, **sans préfixe** de table ([ADR 0005](../decisions/0005-tablegroups-sans-prefixe.md)).
- Seule l'API centrale accède à la base.

## Domaines

| `TableGroup` | Tables                                                                               | Page                       |
| ------------ | ------------------------------------------------------------------------------------ | -------------------------- |
| `core`       | `language`, `session`                                                                | [core.md](core.md)         |
| `projects`   | `project`, `tx_project`, `project_bloc`, `tx_project_bloc`, `stack`, `project_stack` | [projects.md](projects.md) |
| `tickets`    | `ticket`, `status`, `label`, `ticket_label`, `ticket_attachment`                     | [tickets.md](tickets.md)   |
| `diagrams`   | `diagram`                                                                            | [diagrams.md](diagrams.md) |

## Conventions

- **Tables, colonnes et enums** en `snake_case`, tables au singulier (`ticket`, `project_bloc`). Enums préfixés par leur table (`diagram_type`, `ticket_priority`) ([ADR 0007](../decisions/0007-snake-case.md)). Côté TypeScript (Drizzle, API), les noms sont en camelCase et convertis automatiquement.
- **Clés primaires** en `uuid`.
- **Traductions** : tables `tx_<entité>` avec une clé primaire composée (`<entité>_id`, `language_code`) qui référence `language`.
- **Tables de liaison** : `<EntitéA>_<EntitéB>` (ex. `project_stack`, `ticket_label`).
- **Ordre manuel** : colonne `position integer not null`. Jamais `order`, qui est un mot réservé SQL.
- **Horodatage** : `created_at` / `updated_at` (`timestamp`, `default now()`) sur les entités modifiables.
- **Texte riche** : Markdown stocké en `TEXT`.
- **Données semi-structurées** : `JSONB` (ex. `layout_metadata`).
- **Champs obligatoires** : les `slug`, `name` et `color` sont `not null`.

## Règles portées par l'API (pas par la base)

Certaines règles ne sont pas exprimables simplement en contraintes SQL. L'API les applique :

- les `meta_*` d'un projet doivent être remplis pour le publier ([projects.md](projects.md)) ;
- un label et un ticket liés appartiennent au même projet ([tickets.md](tickets.md)) ;
- `start_date` et `end_date` d'un ticket sont remplies automatiquement ([tickets.md](tickets.md)).
