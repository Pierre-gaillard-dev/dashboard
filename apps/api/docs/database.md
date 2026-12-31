# Base de données côté API

> Modèle de données et règles métier : [docs/database/](../../../docs/database/README.md).

## Schéma Drizzle

- Le schéma Drizzle **fait foi** ([ADR 0002](decisions/0002-drizzle.md)) : `src/data/database/<domaine>/<domaine>.tables.ts` (`core`, `projects`, `tickets`, `diagrams`), agrégés par `src/data/database/schema.ts`.
- Côté TypeScript les colonnes sont en camelCase ; `casing: 'snake_case'` (client et drizzle-kit) les convertit en snake_case en base.
- Les enums partagés avec le contrat (`PROJECT_COLORS`, `STATUS_CATEGORIES`, `TICKET_PRIORITIES`, `DIAGRAM_TYPES`, `DIAGRAM_SOURCES`) sont importés de `@dashboard/shared` : une seule liste de valeurs.

## Migrations

- `drizzle/0000_init.sql` : schéma initial (généré).
- `drizzle/0001_seed.sql` : données de départ (migration écrite à la main) : langues `fr` / `en`, statuts « À faire », « En cours », « Terminé ».
- Appliquées au démarrage de l'API (`src/index.ts`), ou avec `db:migrate`.

## Après une modification du schéma

1. `pnpm --filter @dashboard/api db:generate` (nommer la migration : `-- --name <nom>`).
2. Relire le SQL généré dans `drizzle/`.
3. `db:migrate` (ou relancer `dev`).
4. `db:dbml` pour régénérer `docs/database/schema.dbml`.
5. Mettre à jour la page de domaine concernée dans `docs/database/` si une règle métier change.

Pour des données à insérer (seed), créer une migration vide : `pnpm exec drizzle-kit generate --custom --name <nom>`.

## Génération du DBML

`scripts/generate-dbml.ts` utilise `drizzle-dbml-generator`, puis :

- convertit les noms de colonnes en snake_case (le générateur ne connaît pas l'option `casing`) ;
- ajoute un `TableGroup` par fichier de schéma.

Les contraintes `CHECK` n'apparaissent pas dans le DBML : voir le schéma Drizzle et [docs/database/diagrams.md](../../../docs/database/diagrams.md).
