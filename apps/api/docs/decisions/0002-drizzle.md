# 0002 — Drizzle ORM, DBML généré

- Statut : Accepté. Remplace le rôle de « source de vérité » donné à `schema.dbml`.

## Contexte

Il faut un accès à PostgreSQL typé, avec des migrations. Les options étudiées : Drizzle, Prisma, Kysely. Le modèle de données était jusqu'ici décrit à la main en DBML.

## Décision

- **Drizzle ORM**, avec **drizzle-kit** pour les migrations.
- Le **schéma Drizzle** (`apps/api/src/data/database/<domaine>/<domaine>.tables.ts`, un fichier par domaine) **fait foi**.
- `docs/database/schema.dbml` est **généré** depuis Drizzle (ex. `drizzle-dbml-generator`) pour la doc et la visualisation.

## Conséquences

- Une seule source maintenue à la main : pas de divergence entre DBML, schéma et base.
- Le schéma reste en TypeScript proche du SQL. Enums PostgreSQL, JSONB et `WITH RECURSIVE` sont pris en charge.
- Les commentaires et `TableGroup` écrits à la main dans le DBML seront perdus à la génération. Les explications métier vivent dans [docs/database/](../../../../docs/database/README.md).
