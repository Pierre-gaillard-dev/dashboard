# Base de données

> **Source de vérité : [schema.dbml](schema.dbml).** Les pages de ce dossier expliquent le *pourquoi* et les règles métier. Le DBML fait foi pour les noms et les types.

## Principes

- Une instance **PostgreSQL unifiée**.
- Un **schéma unique `public`**, sans schémas PostgreSQL séparés, pour garder la portabilité (SQLite, MySQL) et simplifier l'intégration avec les ORM ([ADR 0002](../decisions/0002-schema-postgres-unique.md)).
- Les domaines sont regroupés par **`TableGroup`** en DBML, **sans préfixe** de table ([ADR 0005](../decisions/0005-tablegroups-sans-prefixe.md)).
- Seule l'API centrale accède à la base.

## Domaines

| `TableGroup` | Tables | Page |
| --- | --- | --- |
| `core` | `Language`, `Session` | [core.md](core.md) |
| `projects` | `Project`, `Tx_project`, `Project_bloc`, `Tx_project_bloc`, `Stack`, `Project_Stack` | [projects.md](projects.md) |
| `tickets` | `Ticket`, `Status`, `Label`, `Ticket_label`, `Ticket_attachment` | [tickets.md](tickets.md) |
| `diagrams` | `Diagram` | [diagrams.md](diagrams.md) |

## Conventions

- **Tables** en `PascalCase` au singulier (`Ticket`, `Project_bloc`). **Enums** préfixés par leur table (`Diagram_type`, `Ticket_priority`).
- **Clés primaires** en `uuid`.
- **Traductions** : tables `Tx_<entité>` avec une clé primaire composée (`<entité>_id`, `language_code`) qui référence `Language`.
- **Tables de liaison** : `<EntitéA>_<EntitéB>` (ex. `Project_Stack`, `Ticket_label`).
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

## À définir

- L'outil de migration et la façon de garder les migrations alignées sur `schema.dbml`.
