# Décisions d'architecture (ADR)

Décisions **transverses** uniquement. Les décisions techniques propres à une app sont dans `apps/<app>/docs/decisions/` (ex. [apps/api](../../apps/api/docs/decisions/README.md)).

Une décision structurante = un fichier `NNNN-titre.md`. On ne modifie pas un ADR accepté : on en écrit un nouveau qui le remplace.

| #                                         | Décision                                                       | Statut                                |
| ----------------------------------------- | -------------------------------------------------------------- | ------------------------------------- |
| [0001](0001-monorepo-hybride.md)          | Monorepo hybride (pnpm pour JS/TS, outils natifs ailleurs)     | Accepté                               |
| [0002](0002-schema-postgres-unique.md)    | Schéma PostgreSQL unique avec préfixage                        | Accepté (préfixage remplacé par 0005) |
| [0003](0003-contrat-openapi.md)           | Contrat OpenAPI entre le backend et les apps natives           | Accepté                               |
| [0004](0004-auth-google-whitelist.md)     | Google OAuth + whitelist d'email                               | Accepté                               |
| [0005](0005-tablegroups-sans-prefixe.md)  | TableGroups sans préfixe de table                              | Accepté                               |
| [0006](0006-contrat-genere-depuis-zod.md) | Contrat Zod comme source, OpenAPI généré, routes `/v1`         | Accepté                               |
| [0007](0007-snake-case.md)                | Noms en base en snake_case                                     | Accepté                               |
| [0008](0008-routes-externes.md)           | Routes des projets externes sous `/v1/external/<consommateur>` | Accepté                               |

## Modèle

```md
# NNNN — Titre

- Statut : Proposé | Accepté | Remplacé par NNNN

## Contexte

## Décision

## Conséquences
```
