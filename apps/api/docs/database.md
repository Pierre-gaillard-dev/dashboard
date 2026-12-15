# Base de données côté API

> Modèle de données et règles métier : [docs/database/](../../../docs/database/README.md).

## Schéma Drizzle

- Le schéma Drizzle **fait foi** ([ADR 0002](decisions/0002-drizzle.md)) : `src/data/database/schema/`, un fichier par domaine (`core`, `projects`, `tickets`, `diagrams`).
- Tant qu'il n'existe pas, [docs/database/schema.dbml](../../../docs/database/schema.dbml) sert de modèle pour l'écrire.

## Migrations

- Générées par `drizzle-kit generate` et commitées dans `drizzle/`.
- Appliquées au démarrage de l'API en production ([docker.md](docker.md)).

## Après une modification du schéma

1. Générer la migration (`drizzle-kit generate`).
2. L'appliquer en local.
3. Régénérer `docs/database/schema.dbml` (ex. `drizzle-dbml-generator`).
4. Mettre à jour la page de domaine concernée dans `docs/database/` si une règle métier change.

## À définir

Les `TableGroup` ne sont probablement pas produits par la génération du DBML : à vérifier, et sinon les ajouter par un post-traitement.
